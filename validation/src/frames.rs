//! Record once into a new directory, then compare decoded pixels on the same GPU.
use image::RgbaImage;
use std::{env, fs, path::PathBuf};

pub struct Frames {
    directory: PathBuf,
    compare: bool,
    changed: usize,
    count: usize,
}

impl Frames {
    pub fn from_args() -> Self {
        let args: Vec<_> = env::args_os().skip(1).collect();
        let (directory, compare) = match args.as_slice() {
            [] => (PathBuf::from("render-output"), false),
            [flag, dir] if flag == "--record" => (PathBuf::from(dir), false),
            [flag, dir] if flag == "--compare" => (PathBuf::from(dir), true),
            _ => panic!("usage: vitra-render-check [--record NEW_DIR | --compare REFERENCE_DIR]"),
        };
        if compare {
            assert!(
                directory.is_dir(),
                "missing reference directory {directory:?}"
            );
        } else {
            fs::create_dir(&directory).unwrap_or_else(|err| {
                panic!("cannot record into {directory:?}: {err}. Use --record with a new directory")
            });
        }
        Self {
            directory,
            compare,
            changed: 0,
            count: 0,
        }
    }

    pub fn check(&mut self, name: &str, actual: &RgbaImage) {
        let path = self.directory.join(format!("{name}.png"));
        self.count += 1;
        if !self.compare {
            actual
                .save(&path)
                .unwrap_or_else(|err| panic!("{path:?}: {err}"));
            return;
        }
        let expected = image::open(&path)
            .unwrap_or_else(|err| panic!("{path:?}: {err}"))
            .into_rgba8();
        assert_eq!(
            expected.dimensions(),
            actual.dimensions(),
            "{name}: size changed"
        );
        let mut changed = 0;
        let mut max_delta = 0;
        for (a, b) in actual.pixels().zip(expected.pixels()) {
            if a != b {
                changed += 1;
                for (l, r) in a.0.iter().zip(b.0) {
                    max_delta = max_delta.max(l.abs_diff(r));
                }
            }
        }
        println!("{name}: {changed} different pixels, max channel delta {max_delta}");
        self.changed += changed;
    }

    pub fn finish(self) {
        assert_eq!(
            self.changed, 0,
            "pixel regression across {} frames",
            self.count
        );
        let action = if self.compare { "matched" } else { "recorded" };
        println!(
            "{} frames {action} in {}",
            self.count,
            self.directory.display()
        );
    }
}
