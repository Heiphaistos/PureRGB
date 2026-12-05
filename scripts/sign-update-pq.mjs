// CI de release : ajoute `pq_signature` (ML-DSA-65) à latest.json, ou signe un fichier isolé.
//   UPDATE_SIGNING_KEY_PQ=<clé secrète base64> node sign-update-pq.mjs <app-id> manifest latest.json
//   UPDATE_SIGNING_KEY_PQ=… node sign-update-pq.mjs <app-id> file <fichier>      -> écrit <fichier>.sig2
// Le message canonique est celui de pq_update.rs (canonical_message / verify_file) : à ne modifier qu'ensemble.
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { ml_dsa65 } from '@noble/post-quantum/ml-dsa.js';

const [appId, mode, file] = process.argv.slice(2);
const key = process.env.UPDATE_SIGNING_KEY_PQ;
if (!appId || !['manifest', 'file'].includes(mode) || !file || !key) {
  console.error('usage: UPDATE_SIGNING_KEY_PQ=… node sign-update-pq.mjs <app-id> manifest|file <fichier>');
  process.exit(2);
}
const DOMAIN = `forge update pq1|${appId}\n`;
const sign = (message) => Buffer.from(ml_dsa65.sign(Buffer.from(message), Buffer.from(key.trim(), 'base64'))).toString('base64');

export function canonicalMessage(manifest) {
  const lines = Object.entries(manifest.platforms ?? {}).map(([p, e]) => `${p}|${e.url}|${e.signature}`).sort();
  if (!manifest.version || !lines.length) throw new Error('manifeste incomplet');
  return `${DOMAIN}version:${manifest.version}\n${lines.join('\n')}\n`;
}

if (mode === 'manifest') {
  const manifest = JSON.parse(fs.readFileSync(file, 'utf8'));
  delete manifest.pq_signature;
  manifest.pq_signature = sign(canonicalMessage(manifest));
  fs.writeFileSync(file, JSON.stringify(manifest, null, 2));
  console.log(`pq_signature ajoutée à ${file}`);
} else {
  const sha = crypto.createHash('sha256').update(fs.readFileSync(file)).digest('hex');
  fs.writeFileSync(`${file}.sig2`, sign(`${DOMAIN}file:${path.basename(file)}\nsha256:${sha}\n`));
  console.log(`signé : ${file}.sig2`);
}
