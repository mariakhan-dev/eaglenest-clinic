const http = require('http');
const fs = require('fs');
const path = require('path');
const port = Number(process.argv[2] || 5173);
const root = process.argv[3] || path.join(process.cwd(), 'dist');
const mime = {'.html':'text/html','.js':'application/javascript','.css':'text/css','.json':'application/json','.png':'image/png','.svg':'image/svg+xml','.ico':'image/x-icon','.woff2':'font/woff2'};
const server = http.createServer((req,res) => {
  const url = decodeURIComponent((req.url || '/').split('?')[0]);
  let file = path.join(root, url === '/' ? '/index.html' : url);
  if (!file.startsWith(root)) { res.statusCode=403; res.end('forbidden'); return; }
  if (!fs.existsSync(file) || fs.statSync(file).isDirectory()) file = path.join(root, 'index.html');
  try { const data = fs.readFileSync(file); res.setHeader('Content-Type', mime[path.extname(file)] || 'application/octet-stream'); res.end(data); }
  catch { res.statusCode=404; res.end('not found'); }
});
server.listen(port, '127.0.0.1', () => console.log('serving', root, 'on', port));
