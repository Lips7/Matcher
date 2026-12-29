import { WASI } from 'node:wasi';
import { argv } from 'node:process';
const [,, wasmPath, ...testArgs] = argv;
const wasi = new WASI({ version: 'preview1', args: [wasmPath, ...testArgs], env: process.env, preopens: {} });
const { instance } = await WebAssembly.instantiate(await (await import('node:fs/promises')).readFile(wasmPath), { wasi_snapshot_preview1: wasi.wasiImport });
wasi.start(instance);
