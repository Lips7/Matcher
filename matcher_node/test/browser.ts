// Serve only the benchmark inputs and generated assets on loopback.
const server = Bun.serve({
  hostname: '127.0.0.1',
  port: 0,
  routes: {
    '/': new Response(`<!doctype html><meta charset="utf-8"><title>Matcher WASM memory (MiB)</title>
<pre></pre><script type="module">
for (const row of ['dictionary,1000,0', 'dictionary,10000,0', 'dictionary,123115,0',
                   'jieba,349046,0', 'jieba,349046,6']) {
  const worker = new Worker('/test/profile.mjs?' + row, { type: 'module' })
  const data = await new Promise(resolve => {
    worker.onmessage = e => resolve(e.data)
    worker.onerror = e => resolve({ error: e.message })
  })
  document.querySelector('pre').textContent += JSON.stringify(data) + '\\n'
  worker.terminate()
}
</script>`, { headers: { 'Content-Type': 'text/html' } }),
    '/test/profile.mjs': new Response(Bun.file('test/profile.mjs')),
    '/dist/index.mjs': new Response(Bun.file('dist/index.mjs')),
    '/dist/matcher.scalar.wasm': new Response(Bun.file('dist/matcher.scalar.wasm')),
    '/dist/matcher.wasm32-wasip1.wasm': new Response(Bun.file('dist/matcher.wasm32-wasip1.wasm')),
    '/data/dictionaries/dictionary.txt': new Response(Bun.file('../data/dictionaries/dictionary.txt')),
    '/data/dictionaries/jieba.txt': new Response(Bun.file('../data/dictionaries/jieba.txt')),
  },
})
console.log(server.url.href)
