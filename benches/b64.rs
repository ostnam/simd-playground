use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use std::{hint::black_box, time::Duration};

use simd_playground::b64;

const SIZES: &[(usize, &str)] = &[
    (4 * 1024, "4 kb"),
    (16 * 1024, "16 kb"),
    (32 * 1024, "32 kb"), // L1d cache on my 7745HX
    (48 * 1024, "48 kb"),
    (512 * 1024, "512 kb"),
    (1024 * 1024, "1 mb"), // L2 cache
    (2 * 1024 * 1024, "2 mb"),
    (24 * 1024 * 1024, "24 mb"),
    (32 * 1024 * 1024, "32 mb"), // L3 cache
    (36 * 1024 * 1024, "36 mb"),
];

pub fn criterion_benchmark(c: &mut Criterion) {
    let mut buf = Box::new([0u8; const { SIZES.last().unwrap().0 }]);
    rand::fill(&mut *buf);
    let mut out = vec![0u8; b64::encoded_len(&*buf)];

    let mut group = c.benchmark_group("b64_vs_memcpy");
    group
        .warm_up_time(Duration::from_millis(500))
        .measurement_time(Duration::from_millis(1000))
        .sample_size(20); // default is 100; lower if still too slow

    for &(len, label) in SIZES {
        let out_len = b64::encoded_len(&buf[..len]);

        group.throughput(Throughput::Bytes(len as u64));

        group.bench_with_input(BenchmarkId::new("encode_avx512", label), &len, |b, &n| {
            let output = &mut out[..out_len];
            b.iter(|| b64::encode_avx512(black_box(&buf[..n]), black_box(&mut output[..])))
        });

        group.bench_with_input(BenchmarkId::new("memcpy", label), &len, |b, &len| {
            b.iter(|| {
                let output = &mut out[..len];
                output.copy_from_slice(&buf[..len]);
                black_box(&output[..len]);
            })
        });
    }

    group.finish();
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
