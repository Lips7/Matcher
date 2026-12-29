# Portable state-log drains

stream-isa-all.patch applies after ../stream-next/stream11-all.patch on 32351e04e4a66b791b19a533964e01e17bae47d6. Source and tests are also separate. The only product change is the accepting_mask helper in search/lanes.rs. No cargo build, Rust compilation or timing ran here.

The new cfg gates mirror search/simd/mod.rs. They select AArch64 little-endian with NEON, or wasm32 with simd128. On other targets the existing SSE2 and scalar paths remain intact. The local rustc --print cfg probes in cfg.txt check the native target defaults and the explicit WebAssembly feature. Both new branches require states.first_chunk::<16>(). The existing scalar loop covers all lengths from zero through fifteen. Each unaligned load reads four initialized u32 values at offsets 0, 4, 8 and 12. The input can start inside an overlapped log. No read crosses its owned end.

NEON uses vcgeq_u32 for the unsigned inclusive comparison. Every active lane becomes two all-one halfwords. UZP1 selects the even halfwords in input order across two registers. Applying weights 1 through 128 to each group of eight and shifting the second group by eight leaves disjoint powers of two. Their horizontal sum fits u16 exactly. WebAssembly uses u32x4_ge with signed narrowing after comparison. A true result is -1 in the signed representation, so narrowing twice preserves its sign and u8x16_bitmask maps it to the matching index. Unsigned narrowing of signed -1 would instead saturate to zero.

The Rust test exhausts all 65,536 lane masks across the unsigned sign boundary, varying vector alignment and tail length. The stream11 test already checks every prefix at several cutoffs including zero and u32::MAX. The independent Python model checks all masks, every clipped prefix and random unsigned boundary cases. It models intrinsic semantics. Actual target tests remain a separate step.

MSRV is Rust 1.91 in matcher_rs/Cargo.toml. msrv.txt records signatures and direct Rustdoc links for every new intrinsic from the Rust 1.91.0 documentation. The NEON calls were stable by 1.59 and the WebAssembly calls by 1.54. msrv.py refreshes these records online. All other checks work offline with the staged files.

```sh
cd /workspace/scratch/ongoing/eleventh/stream-isa
(cd stream11 && git apply --check ../stream-isa-all.patch)
(cd trial && git apply --reverse --check ../stream-isa-all.patch)
python3 -B oracle.py | diff -u oracle.txt -
sha256sum --check manifest.sha256
```
