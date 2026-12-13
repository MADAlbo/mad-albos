//! The replacement of `191ecaed66eea3b1`, which reads and marks the sun shadow tile list
//! (table 0 +0x780) that the title makes `R32_UINT` and fills with packed words.
//!
//! Ported from larp #6313 (merge c90812f210), adapted: upstream's file also pins its count
//! (`eae3498e6553afa8`) and writer (`b8f3f7979d6bbc50`) against each other, and their
//! sources here are MAD Albos', not upstream's, so only the classifier's check is kept. MAD Albos
//! already marks a tile with an `InterlockedOr` of its flag instead of upstream's
//! `typed_rw_store` of the whole word; the check pins that form.

const CLASSIFY: &str = include_str!("../../../shaders/replace/191ecaed66eea3b1.compute.hlsl");

/// The lines of `source` without comments and indentation, empty ones left out.
fn code(source: &str) -> Vec<&str> {
    source
        .lines()
        .map(|l| l.split("//").next().unwrap_or("").trim())
        .filter(|l| !l.is_empty())
        .collect()
}

/// The one line of `lines` that begins with `start`.
fn line<'a>(lines: &[&'a str], start: &str) -> &'a str {
    let found: Vec<&str> = lines.iter().copied().filter(|l| l.starts_with(start)).collect();
    assert_eq!(found.len(), 1, "lines beginning with {start:?}: {found:?}");
    found[0]
}

/// The classifier reads and marks the R32_UINT list through `RWBuffer<uint>`, moving the
/// words as they are, with no `asfloat` or `asuint` (README "Descriptors"): a float view
/// converts the packed bits.
#[test]
fn the_classifier_reads_and_marks_the_tile_list_as_unsigned_words() {
    let lines = code(CLASSIFY);
    assert_eq!(
        line(&lines, "RWBuffer<"),
        "RWBuffer<uint> heap_rwbuffer(uint i) { RWBuffer<uint> r = ResourceDescriptorHeap[i]; return r; }",
        "the classifier's view of the tile list"
    );
    assert_eq!(
        line(&lines, "uint typed_rw_x("),
        "uint typed_rw_x(uint e, uint i) { return heap_rwbuffer(min(e, NULL_SLOT))[min(i, MAX_INDEX)]; }",
        "the classifier's read of a tile word"
    );
    assert_eq!(
        line(&lines, "void mark_tile("),
        "void mark_tile(uint e, uint i) { InterlockedOr(heap_rwbuffer(min(e, NULL_SLOT))[min(i, MAX_INDEX)], 0x4000u); }",
        "the classifier's mark of a tile word"
    );
    let all = lines.join("\n");
    assert!(!all.contains("RWBuffer<float4>"), "a float4 typed view");
    assert!(!all.contains("asfloat(uint4("), "a word replicated into floats");
}
