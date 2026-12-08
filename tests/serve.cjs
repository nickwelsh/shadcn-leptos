const fs = require('node:fs');
const path = require('node:path');
const http = require('node:http');

// A debug catalog WASM can exceed 100 MB. Stream it over HTTP rather than
// base64-encoding it over the browser automation connection.
async function start(web, files) {
  const server = http.createServer((req, res) => {
    const key = new URL(req.url, 'http://localhost').pathname;
    let asset = files.get(key);
    if (!asset && /^\/font\/(index\.css|files\/inter-[\w-]+\.woff2)$/.test(key)) {
      asset = {path:require.resolve('@fontsource-variable/inter/' + key.slice(6)), contentType:key.endsWith('css') ? 'text/css' : 'font/woff2'};
    } else if (!asset && /^\/(?:[\w-]+\/)*[\w-]+\.(js|wasm)$/.test(key)) {
      asset = {path:path.join(web,key), contentType:key.endsWith('.wasm') ? 'application/wasm' : 'text/javascript'};
    }
    if (!asset || (asset.path && !fs.existsSync(asset.path))) { res.writeHead(404); res.end(); return; }
    res.setHeader('Content-Type', asset.contentType);
    if (asset.path) fs.createReadStream(asset.path).pipe(res); else res.end(asset.body);
  });
  await new Promise((resolve,reject) => server.once('error',reject).listen(0, '127.0.0.1', resolve));
  return server;
}

module.exports = async function serve(page, web, files) {
  const server = await start(web, files);
  page.on('close', () => server.close());
  await page.goto(`http://127.0.0.1:${server.address().port}/`);
};
module.exports.start = start;
