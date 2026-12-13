//! Residency: asynchronous paging for committed, read-only textures, and the
//! priorities WDDM evicts by under memory pressure.
//!
//! **Paging.** Adapted from iPixzl/larp, a0267cf.
//!
//! **Priorities** ([`Priority`], `ID3D12Device1::SetResidencyPriority`).
//! Ported from MiniXS v2.2.0-rc.6 (81424a31, its `residency.rs`), itself
//! from larpcity/larp #1450 and #4650 (7bf7cd8). Every heap and committed
//! resource starts at `D3D12_RESIDENCY_PRIORITY_NORMAL`. On 6 to 12 GiB
//! cards under pressure the video memory manager then treats render
//! targets, depth buffers, frame generation surfaces and the card's buffer
//! heaps as it treats cold streamed textures and system-memory staging, and
//! evicts hot frame resources across PCIe: #4650 measured the alias pool's
//! heap alone, left at NORMAL on a card under 10 GiB, taking a scene from
//! 25.9 to 7.7 fps (26.5 to 18-20 fps with it at HIGH). Tiers, inside the
//! range D3D12 guarantees (`LOW` to `HIGH`; `MAXIMUM` is not guaranteed on
//! every system):
//!
//! - [`Priority::Critical`] (`HIGH`, `0xA001_0000`): committed render
//!   targets and depth textures, depth twins, the alias pool's heaps
//!   (`crate::poolheap`, [`alias_pool`]), frame generation and sharpening
//!   surfaces, and heaps of placed card buffers (`crate::heaps`).
//! - [`Priority::Elevated`] (`0x9000_0000`, between `NORMAL` and `HIGH`):
//!   committed unordered-access textures, card buffers shaders write, and
//!   card memory the CPU maps (`GPU_UPLOAD`).
//! - untouched `NORMAL` (`0x7800_0000`): read-only streamed and sampled
//!   textures (those the paging above makes resident), so the system trims
//!   them before hot targets.
//! - [`Priority::Low`] (`LOW`, `0x5000_0000`): upload, read-back and shared
//!   (system memory) heaps and buffers.
//!
//! D3D12 takes a priority on a committed resource or a heap, never on a
//! placed resource (`crate::mips` notes the 0x887A0001 that gives): a placed
//! buffer takes its heap's ([`set_heap`]). `LARP_RESIDENCY_PRIORITY`
//! (default on, `0` off) turns the priorities on or off, for A/B runs;
//! `LARP_RESIDENCY_ALIAS_POOL` (default on, `0` off) the alias pool's heaps
//! alone, which MAD Albos kept at HIGH before (in `crate::poolheap`) and which
//! now also need `LARP_RESIDENCY_PRIORITY` on. Both are read once.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

use windows::Win32::Foundation::{E_NOINTERFACE, E_NOTIMPL};
use windows::Win32::Graphics::Direct3D12::*;
use windows::core::Interface;

// Committed read-only textures can be created before paging completes.
// Submitted lists wait on the GPU. A descriptor rewritten in place may
// already be visible to an earlier list, so its writer waits on the CPU.
// Placed resources stay under their heap's existing residency policy.

struct PagingFence {
    fence: ID3D12Fence,
    value: u64,
}

/// Keep the resource alive until its fence signals. Record a wait only
/// once per queue, even across concurrent command list submissions.
struct Pending {
    resource: ID3D12Resource,
    fence: ID3D12Fence,
    value: u64,
    waited: Vec<usize>,
}

struct Paging {
    /// Fences whose last signal came, for the next enqueue (one fence per
    /// enqueue in flight: the paging queue need not signal them in order).
    free: Vec<PagingFence>,
    pending: Vec<Pending>,
}

// MAD Albos owns one device for the lifetime of the process.
static DEVICE: OnceLock<Option<ID3D12Device3>> = OnceLock::new();
static PAGING: Mutex<Paging> = Mutex::new(Paging {
    free: Vec::new(),
    pending: Vec::new(),
});

/// Entries in [`Paging::pending`]: 0 lets [`gate`] and [`settle`] go by
/// without the lock.
static PENDING: AtomicU64 = AtomicU64::new(0);

/// Textures made resident asynchronously, enqueues refused, CPU waits in
/// [`settle`], queue waits put by [`gate`].
static ASYNC_COUNTS: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

fn paging() -> std::sync::MutexGuard<'static, Paging> {
    PAGING.lock().unwrap_or_else(|e| e.into_inner())
}

/// A resource created with CREATE_NOT_RESIDENT must be enqueued before
/// publication. Older drivers keep the resident creation path.
pub(crate) fn texture_heap_flag(device: &ID3D12Device) -> D3D12_HEAP_FLAGS {
    let paging = DEVICE.get_or_init(|| {
        if !crate::perf_flags::async_resident() {
            return None;
        }
        device
            .cast::<ID3D12Device3>()
            .map_err(|err| {
                tracing::info!(%err, "ID3D12Device3 unavailable, using synchronous texture residency");
            })
            .ok()
    });
    if paging.is_some() {
        D3D12_HEAP_FLAG_CREATE_NOT_RESIDENT
    } else {
        D3D12_HEAP_FLAG_NONE
    }
}

/// Hands `resource`, created not resident ([`texture_heap_flag`]), to the
/// paging queue. `false` where that was refused: the caller lets it go and
/// creates it resident, as before.
pub(crate) fn enqueue(device: &ID3D12Device, resource: &ID3D12Resource) -> bool {
    let Ok(pageable) = resource.cast::<ID3D12Pageable>() else {
        return false;
    };
    let Some(Some(paging_device)) = DEVICE.get() else {
        return false;
    };
    // Creation and enqueue can enter the driver. Keep them out of the lock
    // used by queue submission. The caller has yet to publish the texture.
    let free = paging().free.pop();
    let mut f = match free {
        Some(f) => f,
        // SAFETY: a plain creation.
        None => match unsafe { device.CreateFence::<ID3D12Fence>(0, D3D12_FENCE_FLAG_NONE) } {
            Ok(fence) => PagingFence { fence, value: 0 },
            Err(_) => {
                ASYNC_COUNTS[1].fetch_add(1, Ordering::Relaxed);
                return false;
            }
        },
    };
    let value = f.value + 1;
    // SAFETY: a live pageable of the device and a fence of ours, used by
    // this enqueue alone; the paging queue signals `value` once it is resident.
    let asked = unsafe { paging_device.EnqueueMakeResident(D3D12_RESIDENCY_FLAG_NONE, &[Some(pageable)], &f.fence, value) };
    let mut p = paging();
    if let Err(e) = asked {
        p.free.push(f);
        ASYNC_COUNTS[1].fetch_add(1, Ordering::Relaxed);
        static SAID: AtomicBool = AtomicBool::new(false);
        if !SAID.swap(true, Ordering::Relaxed) {
            tracing::info!(error = %e, "residency: EnqueueMakeResident refused; that texture made resident at its creation (said once)");
        }
        return false;
    }
    f.value = value;
    p.pending.push(Pending {
        resource: resource.clone(),
        fence: f.fence,
        value,
        waited: Vec::new(),
    });
    PENDING.store(p.pending.len() as u64, Ordering::Release);
    ASYNC_COUNTS[0].fetch_add(1, Ordering::Relaxed);
    true
}

/// Takes the entries whose fence came out of the table, their fences back
/// for the next enqueues.
fn prune(p: &mut Paging, retired: &mut Vec<ID3D12Resource>) {
    let mut i = 0;
    while i < p.pending.len() {
        // SAFETY: a plain query (`u64::MAX` once the device is removed).
        if unsafe { p.pending[i].fence.GetCompletedValue() } >= p.pending[i].value {
            let done = p.pending.swap_remove(i);
            retired.push(done.resource);
            p.free.push(PagingFence {
                fence: done.fence,
                value: done.value,
            });
        } else {
            i += 1;
        }
    }
    PENDING.store(p.pending.len() as u64, Ordering::Release);
}

/// Submit a host command list batch behind pending texture paging work.
///
/// # Safety
/// The lists must be closed, valid for this queue, and their resources
/// kept alive until the GPU completes the batch.
pub(crate) unsafe fn execute(queue: &ID3D12CommandQueue, lists: &[Option<ID3D12CommandList>]) {
    gate(queue);
    // SAFETY: the caller meets ExecuteCommandLists' requirements.
    unsafe { queue.ExecuteCommandLists(lists) };
}

fn gate(queue: &ID3D12CommandQueue) {
    if PENDING.load(Ordering::Acquire) == 0 {
        return;
    }
    let mut retired = Vec::new(); // Release COM references outside the paging lock.
    let key = queue.as_raw() as usize;
    let mut p = paging();
    prune(&mut p, &mut retired);
    let mut fallback = Vec::new();
    for e in &mut p.pending {
        if e.waited.contains(&key) {
            continue;
        }
        // SAFETY: our queue and a fence of ours.
        match unsafe { queue.Wait(&e.fence, e.value) } {
            Ok(()) => {
                e.waited.push(key);
                ASYNC_COUNTS[3].fetch_add(1, Ordering::Relaxed);
            }
            Err(err) => {
                // Never submit a reference to memory that is still being paged in.
                fallback.push((e.fence.clone(), e.value));
                static SAID: AtomicBool = AtomicBool::new(false);
                if !SAID.swap(true, Ordering::Relaxed) {
                    tracing::warn!(error = %err, "residency: a queue could not be told to wait for a texture's residency (said once)");
                }
            }
        }
    }
    drop(p);
    for (fence, value) in fallback {
        wait_for(&fence, value);
    }
}

/// Before a view of `resource` is written where a list already sent may
/// read it: waits (on this thread) until the resource is resident, if its
/// residency is still pending.
pub(crate) fn settle(resource: &ID3D12Resource) {
    if PENDING.load(Ordering::Acquire) == 0 {
        return;
    }
    let mut retired = Vec::new();
    let key = resource.as_raw() as usize;
    let wait = {
        let mut p = paging();
        prune(&mut p, &mut retired);
        p.pending
            .iter()
            .find(|e| e.resource.as_raw() as usize == key)
            .map(|e| (e.fence.clone(), e.value))
    };
    if let Some((fence, value)) = wait {
        ASYNC_COUNTS[2].fetch_add(1, Ordering::Relaxed);
        let _zone = larp_tracy::zone!("residency: a view waits for its texture");
        wait_for(&fence, value);
    }
}

fn wait_for(fence: &ID3D12Fence, value: u64) {
    // SAFETY: a null event waits synchronously. On failure, poll until
    // completion or device removal (GetCompletedValue returns u64::MAX).
    unsafe {
        if fence
            .SetEventOnCompletion(value, windows::Win32::Foundation::HANDLE::default())
            .is_err()
        {
            while fence.GetCompletedValue() < value {
                std::thread::yield_now();
            }
        }
    }
}

/// For the line of `crate::made`: textures made resident asynchronously,
/// enqueues refused, views that waited, queue waits.
pub(crate) fn async_counts() -> [u64; 4] {
    ASYNC_COUNTS.each_ref().map(|c| c.load(Ordering::Relaxed))
}

/// Between `D3D12_RESIDENCY_PRIORITY_NORMAL` (`0x7800_0000`) and
/// `D3D12_RESIDENCY_PRIORITY_HIGH` (`0xA001_0000`).
const PRIORITY_ELEVATED: D3D12_RESIDENCY_PRIORITY = D3D12_RESIDENCY_PRIORITY(0x9000_0000_u32 as i32);

/// The residency tier of a committed resource or a heap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Priority {
    /// Render targets, depth buffers, the alias pool's heaps, frame
    /// generation and sharpening surfaces, heaps of card buffers (`HIGH`).
    Critical,
    /// Unordered-access textures, card buffers shaders write, card memory
    /// the CPU maps (above `NORMAL`, below `HIGH`).
    Elevated,
    /// Upload, read-back and shared staging memory (`LOW`).
    Low,
}

impl Priority {
    pub(crate) const fn raw(self) -> D3D12_RESIDENCY_PRIORITY {
        match self {
            Self::Critical => D3D12_RESIDENCY_PRIORITY_HIGH,
            Self::Elevated => PRIORITY_ELEVATED,
            Self::Low => D3D12_RESIDENCY_PRIORITY_LOW,
        }
    }

    const fn bucket(self) -> usize {
        match self {
            Self::Critical => 0,
            Self::Elevated => 1,
            Self::Low => 2,
        }
    }
}

/// Priorities set, by tier (`[Critical, Elevated, Low]`), then failures.
static PRIORITY_COUNTS: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

/// Cleared once if the runtime has no `ID3D12Device1` or no
/// `SetResidencyPriority`.
static PRIORITY_SUPPORTED: AtomicBool = AtomicBool::new(true);

/// Whether priorities are set (`LARP_RESIDENCY_PRIORITY`, default on, `0` off).
pub(crate) fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var("LARP_RESIDENCY_PRIORITY").as_deref() != Ok("0");
        tracing::info!(on, "residency: tiered WDDM residency priorities (LARP_RESIDENCY_PRIORITY)");
        on
    })
}

/// Whether the alias pool's heaps (`crate::poolheap`) are set to
/// [`Priority::Critical`], as the render targets and depth buffers placed in
/// them would be committed (`LARP_RESIDENCY_ALIAS_POOL`, default on, `0`
/// off; needs [`enabled`]).
pub(crate) fn alias_pool() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = enabled() && std::env::var("LARP_RESIDENCY_ALIAS_POOL").as_deref() != Ok("0");
        tracing::info!(on, "residency: the alias pool's heaps at HIGH (LARP_RESIDENCY_ALIAS_POOL)");
        on
    })
}

/// The tier of a committed texture with the bind flags `flags` (target
/// 0x1, depth 0x2, unordered access 0x4, as `D3D12_RESOURCE_FLAGS`), or
/// `None` to leave a read-only texture at `NORMAL`.
pub(crate) const fn for_texture_flags(flags: u32) -> Option<Priority> {
    const ALLOW_RENDER_TARGET: u32 = 1;
    const ALLOW_DEPTH_STENCIL: u32 = 2;
    const ALLOW_UNORDERED_ACCESS: u32 = 4;
    if flags & (ALLOW_RENDER_TARGET | ALLOW_DEPTH_STENCIL) != 0 {
        Some(Priority::Critical)
    } else if flags & ALLOW_UNORDERED_ACCESS != 0 {
        Some(Priority::Elevated)
    } else {
        None
    }
}

/// Sets the priority of a **committed** resource (a placed one takes its
/// heap's: [`set_heap`]).
pub(crate) fn set_resource(device: &ID3D12Device, resource: &ID3D12Resource, priority: Priority) {
    if !enabled() || !PRIORITY_SUPPORTED.load(Ordering::Relaxed) {
        return;
    }
    if let Ok(pageable) = resource.cast::<ID3D12Pageable>() {
        set_pageable(device, &pageable, priority);
    }
}

/// Sets the priority of a heap, and so of every resource placed in it.
pub(crate) fn set_heap(device: &ID3D12Device, heap: &ID3D12Heap, priority: Priority) {
    if !enabled() || !PRIORITY_SUPPORTED.load(Ordering::Relaxed) {
        return;
    }
    if let Ok(pageable) = heap.cast::<ID3D12Pageable>() {
        set_pageable(device, &pageable, priority);
    }
}

fn set_pageable(device: &ID3D12Device, pageable: &ID3D12Pageable, priority: Priority) {
    let Ok(device1) = device.cast::<ID3D12Device1>() else {
        if PRIORITY_SUPPORTED.swap(false, Ordering::Relaxed) {
            tracing::info!("residency: no ID3D12Device1; residency priorities left at their defaults");
        }
        return;
    };
    let objects = [Some(pageable.clone())];
    let priorities = [priority.raw()];
    // SAFETY: one live pageable and one priority, the arrays as long as the count.
    let result = unsafe { device1.SetResidencyPriority(1, objects.as_ptr(), priorities.as_ptr()) };
    match result {
        Ok(()) => {
            PRIORITY_COUNTS[priority.bucket()].fetch_add(1, Ordering::Relaxed);
        }
        Err(e) if e.code() == E_NOTIMPL || e.code() == E_NOINTERFACE => {
            if PRIORITY_SUPPORTED.swap(false, Ordering::Relaxed) {
                tracing::info!(error = %e, "residency: SetResidencyPriority unsupported; priorities left at their defaults");
            }
        }
        Err(e) => {
            PRIORITY_COUNTS[3].fetch_add(1, Ordering::Relaxed);
            static SAID: AtomicBool = AtomicBool::new(false);
            if !SAID.swap(true, Ordering::Relaxed) {
                tracing::debug!(error = %e, ?priority, "residency: SetResidencyPriority failed (said once)");
            }
        }
    }
}

/// The priorities set by tier, then the failures.
#[cfg(test)]
fn priority_counts() -> [u64; 4] {
    PRIORITY_COUNTS.each_ref().map(|c| c.load(Ordering::Relaxed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_12_0;
    use windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC;

    #[test]
    fn the_tiers_stay_within_the_range_d3d12_guarantees() {
        let min = D3D12_RESIDENCY_PRIORITY_MINIMUM.0 as u32;
        let low = Priority::Low.raw().0 as u32;
        let normal = D3D12_RESIDENCY_PRIORITY_NORMAL.0 as u32;
        let elevated = Priority::Elevated.raw().0 as u32;
        let critical = Priority::Critical.raw().0 as u32;
        let max = D3D12_RESIDENCY_PRIORITY_MAXIMUM.0 as u32;
        assert_eq!(low, D3D12_RESIDENCY_PRIORITY_LOW.0 as u32);
        assert_eq!(critical, D3D12_RESIDENCY_PRIORITY_HIGH.0 as u32);
        assert!(min < low && low < normal && normal < elevated && elevated < critical && critical < max);
    }

    #[test]
    fn texture_flags_classify_targets_uavs_and_read_only_textures() {
        assert_eq!(for_texture_flags(0), None);
        assert_eq!(for_texture_flags(0x8), None);
        assert_eq!(for_texture_flags(0x1), Some(Priority::Critical));
        assert_eq!(for_texture_flags(0x2), Some(Priority::Critical));
        assert_eq!(for_texture_flags(0x1 | 0x4), Some(Priority::Critical));
        assert_eq!(for_texture_flags(0x2 | 0x4), Some(Priority::Critical));
        assert_eq!(for_texture_flags(0x4), Some(Priority::Elevated));
    }

    #[test]
    #[ignore = "needs a D3D12 device"]
    fn every_tier_is_set_on_hardware() {
        let mut device: Option<ID3D12Device> = None;
        // SAFETY: plain device creation on the default adapter.
        unsafe { D3D12CreateDevice(None, D3D_FEATURE_LEVEL_12_0, &mut device) }.expect("D3D12CreateDevice");
        let device = device.expect("a D3D12 device");
        let before = priority_counts();

        let default_heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
        let uav_desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: 65536,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
            ..Default::default()
        };
        let mut uav: Option<ID3D12Resource> = None;
        // SAFETY: plain creation of a committed buffer.
        unsafe {
            device.CreateCommittedResource(
                &default_heap,
                D3D12_HEAP_FLAG_NONE,
                &uav_desc,
                D3D12_RESOURCE_STATE_COMMON,
                None,
                &mut uav,
            )
        }
        .expect("a card buffer");
        set_resource(&device, uav.as_ref().expect("a card buffer"), Priority::Elevated);

        let upload_heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_UPLOAD, ..Default::default() };
        let upload_desc = D3D12_RESOURCE_DESC { Flags: Default::default(), ..uav_desc };
        let mut upload: Option<ID3D12Resource> = None;
        // SAFETY: plain creation of a committed upload buffer.
        unsafe {
            device.CreateCommittedResource(
                &upload_heap,
                D3D12_HEAP_FLAG_NONE,
                &upload_desc,
                D3D12_RESOURCE_STATE_GENERIC_READ,
                None,
                &mut upload,
            )
        }
        .expect("an upload buffer");
        set_resource(&device, upload.as_ref().expect("an upload buffer"), Priority::Low);

        let heap_desc = D3D12_HEAP_DESC {
            SizeInBytes: 65536,
            Properties: default_heap,
            Alignment: 0,
            Flags: D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS,
        };
        let mut heap: Option<ID3D12Heap> = None;
        // SAFETY: plain heap creation.
        unsafe { device.CreateHeap(&heap_desc, &mut heap) }.expect("a heap");
        set_heap(&device, heap.as_ref().expect("a heap"), Priority::Critical);

        let after = priority_counts();
        assert_eq!(after[0] - before[0], 1, "the heap at Critical");
        assert_eq!(after[1] - before[1], 1, "the card buffer at Elevated");
        assert_eq!(after[2] - before[2], 1, "the upload buffer at Low");
        assert_eq!(after[3] - before[3], 0, "no failures");
    }
}
