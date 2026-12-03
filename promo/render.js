// VO_JSON=<durations.json from tts.py> must be set.
// Usage: node render.js stills <outdir> t1 t2 ...   |   node render.js video <out.mp4> [fps]   |   node render.js cues <out.json>
const { chromium } = require('playwright');
const { spawn } = require('child_process');
const path = require('path'), fs = require('fs');
(async () => {
  const [mode, out, ...rest] = process.argv.slice(2);
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1920, height: 1080 }, deviceScaleFactor: 1 });
  const vo = JSON.parse(fs.readFileSync(process.env.VO_JSON, 'utf8'));
  // Lines without word timings (e.g. a human recording) get even estimates from the script.
  const script = JSON.parse(fs.readFileSync(require('path').join(__dirname, 'voiceover.json'), 'utf8'));
  vo.words = vo.words || {};
  for (const line of script.lines) {
    if (vo.words[line.id]) continue;
    const ws = line.text.split(/\s+/), total = ws.join(' ').length, d = vo.durations[line.id];
    let pos = 0;
    vo.words[line.id] = ws.map(w => { const a = pos / total * d; pos += w.length + 1; return [w, a, pos / total * d]; });
  }
  await page.addInitScript(d => { window.VO_DATA = d; }, vo);
  await page.goto('file://' + path.join(__dirname, 'scene.html'));
  await page.evaluate(() => document.fonts.ready);
  const meta = await page.evaluate(() => window.META);
  if (mode === 'cues') { fs.writeFileSync(out, JSON.stringify(meta, null, 1)); }
  else if (mode === 'stills') {
    fs.mkdirSync(out, { recursive: true });
    for (const t of rest) { await page.evaluate(t => window.render(t), +t); await page.screenshot({ path: `${out}/t${t}.png` }); }
  } else if (mode === 'video') {
    const fps = +(rest[0] || 60); const n = Math.round(meta.duration * fps);
    const ff = spawn('ffmpeg', ['-y', '-loglevel', 'error', '-f', 'image2pipe', '-framerate', String(fps), '-i', '-',
      '-c:v', 'libx264', '-preset', 'slow', '-crf', '14', '-pix_fmt', 'yuv420p', '-tune', 'animation', out], { stdio: ['pipe', 'inherit', 'inherit'] });
    for (let i = 0; i < n; i++) {
      await page.evaluate(t => window.render(t), i / fps);
      const buf = await page.screenshot({ type: 'png' });
      if (!ff.stdin.write(buf)) await new Promise(r => ff.stdin.once('drain', r));
      if (i % (fps * 5) === 0) process.stderr.write(`frame ${i}/${n}\n`);
    }
    ff.stdin.end(); await new Promise(r => ff.on('close', r));
  }
  await browser.close();
})();
