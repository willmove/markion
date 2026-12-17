//! Copied into a disposable source archive as an example. Do not mix with GUI timings.
use markion::{MarkdownDocument, VisualBlock};
use std::hint::black_box;
use std::time::Instant;

fn visit(rows: &[VisualBlock]) -> (u128, usize) {
    let now = Instant::now();
    let mut total = 0;
    for block in rows {
        // Deref requests absolute content. source_span alone can avoid realization.
        let content = black_box(&**block);
        total += content.source_range.len() + content.editable_runs.len();
    }
    (now.elapsed().as_nanos(), black_box(total))
}

fn main() {
    println!(
        "bytes,round,blocks,edits,edits_ns,tail_first_ns,tail_warm_ns,rest_first_ns,rest_warm_ns"
    );
    for path in std::env::args_os().skip(1) {
        let text = std::fs::read_to_string(path).unwrap();
        for round in 0..22 {
            let mut doc = MarkdownDocument::from_text(&text);
            let original = doc.visual_blocks_shared();
            let mut last = original.clone();
            let now = Instant::now();
            for i in 0..96 {
                doc.replace_range(i..i, "x");
                last = black_box(doc.visual_blocks_shared());
            }
            let elapsed = now.elapsed().as_nanos();
            let (rest, tail) = last.split_at(last.len().checked_sub(32).unwrap());
            let (first, a) = visit(tail);
            let (warm, b) = visit(tail);
            let (other, c) = visit(rest);
            let (again, d) = visit(rest);
            assert_eq!((a, c), (b, d));
            assert_eq!(doc.text(), format!("{}{text}", "x".repeat(96)));
            for (row, old) in tail.iter().rev().zip(original.iter().rev()) {
                assert_eq!(row.source_range.start, old.source_range.start + 96);
                assert_eq!(row.source_range.end, old.source_range.end + 96);
                assert_eq!(row.source_range, row.source_span());
            }
            for row in last.iter() {
                assert_eq!(row.source_range, row.source_span());
                assert!(doc.text().get(row.source_range.clone()).is_some());
            }
            if round >= 2 {
                println!(
                    "{},{},{},96,{elapsed},{first},{warm},{other},{again}",
                    text.len(),
                    round - 2,
                    last.len()
                );
            }
        }
    }
}
