import { createReadStream, statSync } from 'node:fs'
import { createServer } from 'node:http'
import { extname, join, normalize, resolve } from 'node:path'
import { pipeline } from 'node:stream'
import { createGzip } from 'node:zlib'

const root = resolve(import.meta.dirname, '../.output/public')
const port = Number(process.env.PORT ?? 3100)
const types = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.css': 'text/css', '.svg': 'image/svg+xml', '.png': 'image/png', '.json': 'application/json', '.txt': 'text/plain; charset=utf-8', '.xml': 'application/xml' }
const isFile = (path) => statSync(path, { throwIfNoEntry: false })?.isFile()

createServer((request, response) => {
  const path = join(root, normalize(decodeURIComponent(new URL(request.url, 'http://x').pathname)))
  const found = [path, join(path, 'index.html')].find((p) => p.startsWith(root) && isFile(p))
  const file = found ?? join(root, '404.html')
  const headers = { 'content-type': types[extname(file)] ?? 'application/octet-stream', 'cache-control': file.includes('/_nuxt/') ? 'public, max-age=31536000, immutable' : 'no-cache' }
  const zip = /gzip/.test(request.headers['accept-encoding'] ?? '') && !file.endsWith('.png')
  response.writeHead(found ? 200 : 404, zip ? { ...headers, 'content-encoding': 'gzip' } : headers)
  pipeline([createReadStream(file), ...(zip ? [createGzip()] : []), response], () => {})
}).listen(port, () => console.log(`http://localhost:${port}`))
