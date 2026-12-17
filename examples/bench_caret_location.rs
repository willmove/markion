//! Measure only the source-coordinate lookup. Pass the two generated documents.
use markion::MarkdownDocument;
use std::{hint::black_box, time::Instant};

fn main() {
    println!("bytes,position,sample,elapsed_ns");
    for path in std::env::args_os().skip(1) {
        let doc = MarkdownDocument::open(path).unwrap();
        let length = doc.text().len();
        for (position, offset) in [("start", 0), ("middle", length / 2), ("end", length)] {
            for i in 0..105 {
                let start = Instant::now();
                let result = black_box(doc.line_column_at(black_box(offset)));
                let elapsed = start.elapsed().as_nanos();
                if i >= 5 {
                    println!("{length},{position},{i},{elapsed}");
                }
                assert!(result.0 > 0 && result.1 > 0);
            }
        }
    }
}
