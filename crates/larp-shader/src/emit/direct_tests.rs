//! Table constant views read through root SRVs of their own ([`super::DirectConstant`],
//! larp #3458): which views a program reads so, which stay in the lists (`t<SLOT_TABLES>`),
//! and how many it keeps within its stage's share of the root signature. Ported from the
//! PR's `buffer_tests.rs` cases, which MAD Albos' tree does not have; the programs are built
//! here as `widen_tests` builds its own, translated through `emit` and validated where
//! `dxil.dll` is.

use super::{DirectConstant, HostShader, SLOT_DIRECT_BASE, SLOT_TABLES, is_direct_constant_slot, lower, validator};
use crate::native::{ComputeIo, HwStage, NativeProgram, ResourceType, RootParam, RootType, StageIo, UsedResource};
use crate::{io, ir, resource, structure};

const S_ENDPGM: u32 = 0xBF81_0000;

/// SOP1 `s_mov_b32 sdst, src0`.
const fn s_mov_b32(sdst: u8, src0: u8) -> u32 {
    0xBE80_0000 | (sdst as u32) << 16 | 0x03 << 8 | src0 as u32
}

/// SMEM `s_load_dwordx4 s[dst:dst+3], s[base:base+1], 0` (soffset = null).
const fn s_load_dwordx4(dst: u8, base: u8) -> [u32; 2] {
    [0x3D << 26 | 0x02 << 18 | (dst as u32) << 6 | (base as u32 >> 1), 125 << 25]
}

/// VOP1 `op vdst, src0` (`src0`: 0..105 = SGPR, 256..511 = VGPR).
const fn vop1(op: u16, vdst: u8, src0: u16) -> u32 {
    0x7E00_0000 | (vdst as u32) << 17 | (op as u32) << 9 | (src0 as u32 & 0x1FF)
}

const fn sgpr(n: u8) -> u16 {
    n as u16
}

/// MUBUF `buffer_store_dword vdata, off, s[srsrc:srsrc+3], 0 offset:byte_off`.
const fn buffer_store_dword(vdata: u8, srsrc: u8, byte_off: u16) -> [u32; 2] {
    [
        0x38 << 26 | 0x1C << 18 | (byte_off as u32 & 0xFFF),
        0x80 << 24 | ((srsrc as u32 >> 2) & 0x1F) << 16 | (vdata as u32) << 8,
    ]
}

/// MUBUF `op vdata, vaddr, s[srsrc:srsrc+3], 0 [idxen] offset:byte_off`.
const fn mubuf(op: u8, vdata: u8, vaddr: u8, srsrc: u8, idxen: bool, byte_off: u16) -> [u32; 2] {
    [
        0x38 << 26 | (op as u32 >> 7 & 1) << 25 | (op as u32 & 0x7F) << 18 | (idxen as u32) << 13 | (byte_off as u32 & 0xFFF),
        0x80 << 24 | ((srsrc as u32 >> 2) & 0x1F) << 16 | (vdata as u32) << 8 | vaddr as u32,
    ]
}

/// SMEM `op s[dst..], s[base:base+1], offset` with SGPR `soffset` (125: none).
const fn smem(op: u8, dst: u8, base: u8, offset: u32, soffset: u8) -> [u32; 2] {
    [0x3D << 26 | (op as u32) << 18 | (dst as u32) << 6 | (base as u32 >> 1), (soffset as u32) << 25 | (offset & 0x1F_FFFF)]
}
const S_LOAD_DWORDX4: u8 = 0x02;
const S_BUFFER_LOAD_DWORD: u8 = 0x08;
const S_BUFFER_LOAD_DWORDX4: u8 = 0x0A;
const NO_SOFFSET: u8 = 125;

/// The heap handles the last lowering made.
fn handles() -> Vec<(bool, bool)> {
    super::shader::HEAP_HANDLES.with(|h| h.take())
}

/// `shader` through `dxil.dll` where it is.
fn validated(shader: HostShader) -> HostShader {
    if let Ok(mut v) = validator::Validator::load(validator::Validator::default_path().as_deref()) {
        let mut copy = shader.dxil.clone();
        v.validate(&mut copy).expect("DXIL validation failed");
    }
    shader
}

/// `native` translated as `emit` does.
fn emitted(native: &NativeProgram) -> HostShader {
    let p = ir::build(&native.code, native.wave64, native.vgprs).expect("ir::build");
    let st = structure::structure(&p).expect("structure");
    let res = resource::track(&p, &native.layout, native.stage, Some(&st)).expect("resource::track");
    let io = io::raise(&p, native).expect("io::raise");
    let c = crate::dxbc::Container { digest: [0; 16], version: (0, 0), size: 0, parts: Vec::new(), raw: &[] };
    super::shader::HEAP_HANDLES.with(|h| h.borrow_mut().clear());
    validated(super::emit(&c, native, &p, &st, &io, &res).expect("emit"))
}

/// A one-thread console compute program: 4 dwords of root constants in `s0..s3` (copied to
/// `v1..v4`), a table at user data `s4` whose entry 0 is a raw buffer (`s[8:11]`) and, with
/// `constants`, whose entry 1 is a constant view; runs `body`, then stores `v0` to byte 0 of
/// the buffer.
fn compute(body: &[u32], constants: bool) -> NativeProgram {
    let mut words = vec![s_mov_b32(5, 0x80)];
    words.extend_from_slice(&s_load_dwordx4(8, 4));
    for i in 0..4u8 {
        words.push(vop1(0x001, i + 1, sgpr(i)));
    }
    words.extend_from_slice(body);
    words.extend_from_slice(&buffer_store_dword(0, 8, 0));
    words.push(S_ENDPGM);
    let uav = UsedResource {
        kind: ResourceType::Uav,
        root: RootType::Table,
        table_offset_dwords: 0,
        lower_bound: 0,
        stride: 0,
        dwords: 4,
        user_data: 4,
        slot: 1,
    };
    let mut used = vec![uav];
    if constants {
        used.push(UsedResource { table_offset_dwords: 8, kind: ResourceType::Cbv, ..uav });
    }
    NativeProgram {
        stage: HwStage::Cs,
        wave64: false,
        vgprs: 8,
        layout: vec![
            RootParam { root: RootType::Constants, table_offset_dwords: 0, sgprs: 4, base_register: 0, user_data: 0, slot: 0 },
            RootParam { root: RootType::Table, table_offset_dwords: 0, sgprs: 1, base_register: 0, user_data: 4, slot: 1 },
        ],
        used,
        io: StageIo::Cs(ComputeIo {
            rsrc2: 5 << 1, // 5 user SGPRs: s0..s4
            threads: [1, 1, 1],
        }),
        code: words.iter().flat_map(|w| w.to_le_bytes()).collect(),
    }
}

/// [`compute`] with a constant view at entry 1 of the table, through `emit`: the translation
/// and how many heap handles it made (the stored-to view's is one).
fn constants_cs(body: &[u32]) -> (HostShader, usize) {
    let shader = emitted(&compute(body, true));
    (shader, handles().len())
}

/// A mesh program of one table (user data `s8`) whose entry 0 is a raw buffer (`s[12:15]`):
/// `v0` = its lane, then `body`, then `v0` stored to byte 0 of the buffer. Through `emit`.
fn mesh(body: &[u32]) -> HostShader {
    let mut words = vec![s_mov_b32(9, 0x80)];
    words.extend_from_slice(&s_load_dwordx4(12, 8));
    // v_mbcnt_lo_u32_b32 v0, -1, 0
    words.extend([0xD765_0000, 193 | 128 << 9]);
    words.extend_from_slice(body);
    words.extend_from_slice(&buffer_store_dword(0, 12, 0));
    words.push(S_ENDPGM);
    emitted(&NativeProgram {
        stage: HwStage::Ms,
        wave64: false,
        vgprs: 8,
        layout: vec![RootParam { root: RootType::Table, table_offset_dwords: 0, sgprs: 1, base_register: 0, user_data: 0, slot: 0 }],
        used: vec![UsedResource {
            kind: ResourceType::Uav,
            root: RootType::Table,
            table_offset_dwords: 0,
            lower_bound: 0,
            stride: 0,
            dwords: 4,
            user_data: 0,
            slot: 0,
        }],
        io: StageIo::Ms(crate::native::MeshIo {
            outputs: Vec::new(),
            clip_cntl: 0,
            threads: 32,
            max_vertices: 3,
            max_primitives: 1,
            topology: 2,
            lds_bytes: 0,
        }),
        code: words.iter().flat_map(|w| w.to_le_bytes()).collect(),
    })
}

/// The root signature dwords of `s`'s bindings, as `larp-gpu`'s host pipeline lays them out
/// (a root UAV taken as two).
fn root_dwords(s: &HostShader) -> u32 {
    let srvs: u32 = s.root_srvs.iter().map(|&r| if r == SLOT_TABLES { 1 } else { 2 }).sum();
    s.user_data_dwords() + srvs + 2 * (s.root_cbvs.len() + s.root_uavs.len()) as u32
}

/// A table's constant view read only at offsets fixed in the code is read through a root
/// SRV of its own at byte 0: no heap handle (no list word) is made for it.
#[test]
fn a_constant_view_read_at_fixed_offsets_is_a_root_srv_of_its_own() {
    if !super::direct_constants_enabled() {
        return;
    }
    // s[12:15] = entry 1's descriptor; s[16:19] = its bytes 16..32; v0 = s17.
    let mut body = smem(S_LOAD_DWORDX4, 12, 4, 32, NO_SOFFSET).to_vec();
    body.extend(smem(S_BUFFER_LOAD_DWORDX4, 16, 12, 16, NO_SOFFSET));
    body.push(vop1(0x001, 0, sgpr(17)));
    let (shader, handles) = constants_cs(&body);
    assert_eq!(shader.direct_constants, [DirectConstant { root_slot: SLOT_DIRECT_BASE, table_param: 1, entry: 1, end: 32 }]);
    assert!(shader.root_srvs.contains(&SLOT_DIRECT_BASE), "{:?}", shader.root_srvs);
    assert_eq!(handles, 1, "the stored-to view's heap handle alone");
    // Read through the lists, as a replacement's interface has it.
    let (lists, handles) = lower::with_lists(|| constants_cs(&body));
    assert!(lists.direct_constants.is_empty() && !lists.root_srvs.contains(&SLOT_DIRECT_BASE));
    assert_eq!(handles, 2);
    // The quad mask variant too: its root SRVs must not push a pipeline that fit past 64
    // dwords, and its stage cannot fall back to the lists (`larp-gpu`'s `host::bindings`).
    let (quad, handles) = lower::with_quad_mask(|| constants_cs(&body));
    assert!(quad.direct_constants.is_empty() && !quad.root_srvs.contains(&SLOT_DIRECT_BASE));
    assert_eq!(handles, 2);
}

/// A constant view read at an offset the code computes, read as a buffer too, or in a
/// table the code also reads at a place it computes stays in the lists.
#[test]
fn a_constant_view_read_otherwise_stays_in_the_lists() {
    let load = smem(S_LOAD_DWORDX4, 12, 4, 32, NO_SOFFSET);
    // At s0, a root constant.
    let computed = [&load[..], &smem(S_BUFFER_LOAD_DWORDX4, 16, 12, 0, 0), &[vop1(0x001, 0, sgpr(17))]].concat();
    // At 16, and as a buffer (`buffer_load_dword v0, off, s[12:15], 0`).
    let as_buffer = [&load[..], &smem(S_BUFFER_LOAD_DWORDX4, 16, 12, 16, NO_SOFFSET), &mubuf(0x0C, 0, 0, 12, false, 0)].concat();
    // At 16, beside a descriptor of the table at s7 = s0 << 5 (`s_lshl_b32 s7, s0, 5`).
    let picked = [
        &load[..],
        &smem(S_BUFFER_LOAD_DWORDX4, 16, 12, 16, NO_SOFFSET),
        &[0x8000_0000 | 0x1E << 23 | 7 << 16 | 133 << 8],
        &smem(S_LOAD_DWORDX4, 20, 4, 0, 7),
        &smem(S_BUFFER_LOAD_DWORD, 24, 20, 0, NO_SOFFSET),
        &[vop1(0x001, 0, sgpr(24))],
    ]
    .concat();
    for (what, body) in [("computed", computed), ("as a buffer", as_buffer), ("picked", picked)] {
        let (shader, handles) = constants_cs(&body);
        assert!(shader.direct_constants.is_empty(), "{what}: {:?}", shader.direct_constants);
        assert!(!shader.root_srvs.iter().any(|&s| is_direct_constant_slot(s)), "{what}");
        assert!(handles >= 2, "{what}: the view's heap handle too");
    }
}

/// A view read through a root SRV of its own that the code reads otherwise too (here as a
/// buffer, which [`lower`]'s own search would not have taken) is read through the lists at
/// the attempt after: the translation stands, with no root SRV of its own.
#[test]
fn a_root_srv_view_found_read_otherwise_goes_back_to_the_lists() {
    if !super::direct_constants_enabled() {
        return;
    }
    let mut body = smem(S_LOAD_DWORDX4, 12, 4, 32, NO_SOFFSET).to_vec();
    body.extend(smem(S_BUFFER_LOAD_DWORDX4, 16, 12, 16, NO_SOFFSET));
    body.extend(mubuf(0x0C, 0, 0, 12, false, 0));
    lower::FORCED_DIRECT.set(Some(((1, 1), 32, 1)));
    let (shader, handles) = constants_cs(&body);
    assert_eq!(lower::FORCED_DIRECT.take(), None, "taken");
    assert!(shader.direct_constants.is_empty(), "{:?}", shader.direct_constants);
    assert!(!shader.root_srvs.iter().any(|&s| is_direct_constant_slot(s)));
    assert!(handles >= 2);
}

/// Sixteen constant views, entry 16 read three times and entry 15 twice: a mesh program
/// reads as many through root SRVs of their own as keep its bindings within 30 dwords,
/// most read first, then by place; a compute program all sixteen, within 56.
#[test]
fn root_srvs_of_constant_views_keep_within_the_stages_budget() {
    if !super::direct_constants_enabled() {
        return;
    }
    let views = |table: u8| {
        let mut body = Vec::new();
        for entry in 1..=16u32 {
            body.extend(smem(S_LOAD_DWORDX4, 16, table, 32 * entry, NO_SOFFSET));
            for k in 0..entry.saturating_sub(13).max(1) {
                body.extend(smem(S_BUFFER_LOAD_DWORD, 20 + k as u8, 16, 4 * k, NO_SOFFSET));
            }
        }
        body
    };
    let order = |s: &HostShader| s.direct_constants.iter().map(|d| (d.root_slot, d.entry)).collect::<Vec<_>>();
    let mesh = mesh(&views(8));
    let kept = mesh.direct_constants.len();
    assert!((3..16).contains(&kept), "{:?}", order(&mesh));
    assert!(root_dwords(&mesh) <= 30, "{} dwords: {:?}", root_dwords(&mesh), order(&mesh));
    let want: Vec<(u8, u32)> =
        [16, 15].into_iter().chain(1..).take(kept).enumerate().map(|(k, e)| (SLOT_DIRECT_BASE + k as u8, e)).collect();
    assert_eq!(order(&mesh), want);
    let compute = emitted(&compute(&views(4), false));
    assert_eq!(compute.direct_constants.len(), 16, "{:?}", order(&compute));
    assert!(root_dwords(&compute) <= 56, "{} dwords", root_dwords(&compute));
}

/// `LARP_DIRECT_CONSTANTS`: on unless exactly `0`.
#[test]
fn direct_constants_are_on_unless_switched_off() {
    use std::ffi::OsStr;
    assert!(super::direct_constants_from(None));
    assert!(super::direct_constants_from(Some(OsStr::new("1"))));
    assert!(super::direct_constants_from(Some(OsStr::new(""))));
    assert!(!super::direct_constants_from(Some(OsStr::new("0"))));
}
