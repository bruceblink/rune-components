use rune::{Env, Runtime};
use rune_component_contracts::{EditMode, ProgressState};

use crate::component_view::view;
use crate::model::{Consumer, Fixture, Variant};

pub(super) fn run() {
    use std::time::Instant;
    let variants = [Variant::Raw, Variant::Kit, Variant::Wrapped];
    let mut seed = 0x22a17_u64;
    let fixture = |v| {
        Fixture::new(
            Consumer::RoamSend,
            v,
            true,
            EditMode::Editable,
            ProgressState::Measured {
                done: 50,
                total: 100,
            },
        )
    };
    let mut order = [0usize, 1, 2];
    // Randomized blocks; each implementation receives identical warmup and measured workloads.
    for block in 0..36 {
        for i in (1..3).rev() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            order.swap(i, ((seed >> 32) as usize) % (i + 1));
        }
        for idx in order {
            let v = variants[idx];
            let start = Instant::now();
            let mut rt = Runtime::new(fixture(v), view, (390., 240.), Env::new(true, 1.));
            rt.frame(0.);
            std::hint::black_box(rt.accessibility_tree());
            let us = start.elapsed().as_micros();
            if block >= 6 {
                println!("sample,create,{v:?},{block},0,{us}");
            }
            for rate in [10u32, 60] {
                for i in 0u32..12 {
                    let start = Instant::now();
                    rt.update(|s, _| {
                        s.progress = ProgressState::Measured {
                            done: u64::from(i + 1),
                            total: 100,
                        }
                    });
                    rt.frame(1.0 / f64::from(rate));
                    std::hint::black_box(rt.accessibility_tree());
                    let us = start.elapsed().as_micros();
                    if block >= 6 {
                        println!("sample,update{rate},{v:?},{block},{i},{us}");
                    }
                }
            }
        }
    }
}
