//! Release-mode model timings for the phase-four mixed documents.
//! Report every measured edit. No wall clock threshold belongs in CI.
use markion::MarkdownDocument;
use std::time::Instant;

fn main() {
    println!(
        "bytes,position,offset,operation,iteration,mutation_us,semantic_us,visual_us,identity_us,total_us,rebuilt,reused,candidates"
    );
    for path in std::env::args_os().skip(1) {
        let source = std::fs::read_to_string(path).unwrap();
        let sections: Vec<_> = source
            .match_indices("## Section ")
            .map(|(i, _)| i)
            .collect();
        for (position, offset) in [
            ("start", 0),
            ("middle", sections[sections.len() / 2]),
            ("end", source.len()),
        ] {
            let mut doc = MarkdownDocument::from_text(&source);
            let mut visible = doc.visual_blocks_shared();
            assert!(!visible.is_empty());
            for i in 0..55 {
                for (operation, remove, text) in [("insert", 0, "x"), ("backspace", 1, "")] {
                    let started = Instant::now();
                    doc.replace_range(offset..offset + remove, text);
                    let mutation = started.elapsed();
                    let (next, stats) = doc.visual_blocks_shared_with_profile();
                    // Keep the previous frame alive during derivation, as in the desktop list.
                    visible = std::hint::black_box(next);
                    let total = started.elapsed();
                    assert!(!stats.cache_hit && stats.visual_blocks == visible.len());
                    if i >= 5 {
                        println!(
                            "{},{position},{offset},{operation},{},{},{},{},{},{},{},{},{}",
                            source.len(),
                            i - 5,
                            mutation.as_micros(),
                            stats.semantic_update.as_micros(),
                            stats.visual_build.as_micros(),
                            stats.identity_reconcile.as_micros(),
                            total.as_micros(),
                            stats.rebuilt_visual_blocks,
                            stats.reused_visual_blocks,
                            stats.identity_candidates
                        );
                    }
                }
                assert_eq!(doc.text(), source);
                assert!(std::sync::Arc::ptr_eq(
                    &visible,
                    &doc.visual_blocks_shared()
                ));
            }
        }
    }
}
