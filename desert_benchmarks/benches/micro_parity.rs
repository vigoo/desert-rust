use criterion::{criterion_group, criterion_main, Criterion};
use desert_rust::{
    deserialize, serialize_to_byte_vec, BinaryCodec, BinaryInput, BinaryOutput, DeduplicatedString,
    OwnedInput,
};
use std::collections::HashMap;
use std::hint::black_box;

#[derive(Debug, Clone, PartialEq, BinaryCodec)]
#[desert(evolution(FieldAdded("tags", Vec::new())))]
struct BenchRecord {
    id: i32,
    name: String,
    score: f64,
    active: bool,
    tags: Vec<String>,
}

fn bench_micro_parity(c: &mut Criterion) {
    let mut g = c.benchmark_group("micro_parity");

    g.bench_function("serialize_i32", |b| {
        b.iter(|| black_box(serialize_to_byte_vec(black_box(&123456789i32)).unwrap()))
    });

    let i32_wire = serialize_to_byte_vec(&123456789i32).unwrap();
    g.bench_function("deserialize_i32", |b| {
        b.iter(|| black_box(deserialize::<i32>(black_box(&i32_wire)).unwrap()))
    });

    let s43 = "The quick brown fox jumps over the lazy dog".to_string();
    g.bench_function("serialize_string_43b", |b| {
        b.iter(|| black_box(serialize_to_byte_vec(black_box(&s43)).unwrap()))
    });

    let s43_wire = serialize_to_byte_vec(&s43).unwrap();
    g.bench_function("deserialize_string_43b", |b| {
        b.iter(|| black_box(deserialize::<String>(black_box(&s43_wire)).unwrap()))
    });

    let opt = Some(42i32);
    g.bench_function("roundtrip_option_i32", |b| {
        b.iter(|| {
            let wire = serialize_to_byte_vec(black_box(&opt)).unwrap();
            black_box(deserialize::<Option<i32>>(&wire).unwrap())
        })
    });

    let v1000: Vec<i32> = (0..1000).collect();
    g.bench_function("roundtrip_vec_i32_1000", |b| {
        b.iter(|| {
            let wire = serialize_to_byte_vec(black_box(&v1000)).unwrap();
            black_box(deserialize::<Vec<i32>>(&wire).unwrap())
        })
    });

    let v10000: Vec<i32> = (0..10000).collect();
    g.bench_function("roundtrip_vec_i32_10000", |b| {
        b.iter(|| {
            let wire = serialize_to_byte_vec(black_box(&v10000)).unwrap();
            black_box(deserialize::<Vec<i32>>(&wire).unwrap())
        })
    });

    let vstr100: Vec<String> = (0..100).map(|i| format!("item{i}")).collect();
    g.bench_function("roundtrip_vec_string_100", |b| {
        b.iter(|| {
            let wire = serialize_to_byte_vec(black_box(&vstr100)).unwrap();
            black_box(deserialize::<Vec<String>>(&wire).unwrap())
        })
    });

    let map100: HashMap<String, i32> = (0..100).map(|i| (format!("key{i}"), i)).collect();
    g.bench_function("roundtrip_map_string_i32_100", |b| {
        b.iter(|| {
            let wire = serialize_to_byte_vec(black_box(&map100)).unwrap();
            black_box(deserialize::<HashMap<String, i32>>(&wire).unwrap())
        })
    });

    let b4096: Vec<u8> = vec![b'x'; 4096];
    g.bench_function("roundtrip_bytes_4096", |b| {
        b.iter(|| {
            let wire = serialize_to_byte_vec(black_box(&b4096)).unwrap();
            black_box(deserialize::<Vec<u8>>(&wire).unwrap())
        })
    });

    let b65536: Vec<u8> = vec![b'x'; 65536];
    g.bench_function("roundtrip_bytes_65536", |b| {
        b.iter(|| {
            let wire = serialize_to_byte_vec(black_box(&b65536)).unwrap();
            black_box(deserialize::<Vec<u8>>(&wire).unwrap())
        })
    });

    g.bench_function("roundtrip_compressed_4096", |b| {
        b.iter(|| {
            let mut out: Vec<u8> = Vec::with_capacity(256);
            out.write_compressed(black_box(&b4096), Default::default())
                .unwrap();
            let mut input = OwnedInput::new(out);
            black_box(input.read_compressed().unwrap())
        })
    });

    let rec = BenchRecord {
        id: 12345,
        name: "benchmark-record-name".to_string(),
        score: 0.1234,
        active: true,
        tags: vec![
            "alpha".to_string(),
            "beta".to_string(),
            "gamma".to_string(),
            "delta".to_string(),
        ],
    };
    g.bench_function("roundtrip_evolved_record", |b| {
        b.iter(|| {
            let wire = serialize_to_byte_vec(black_box(&rec)).unwrap();
            black_box(deserialize::<BenchRecord>(&wire).unwrap())
        })
    });

    let dedup100: Vec<DeduplicatedString> = (0..100)
        .map(|_| DeduplicatedString("repeated-deduplicated-string".to_string()))
        .collect();
    g.bench_function("roundtrip_dedup_strings_100", |b| {
        b.iter(|| {
            let wire = serialize_to_byte_vec(black_box(&dedup100)).unwrap();
            black_box(deserialize::<Vec<DeduplicatedString>>(&wire).unwrap())
        })
    });

    g.finish();
}

criterion_group!(benches, bench_micro_parity);
criterion_main!(benches);
