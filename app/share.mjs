// FALLBACK ONLY since Dec 2026: publishing is `cargo xtask share` and `cargo xtask release` (crates/xtask), which
// `npm run share`, `beta` and `release` run. This script stays for `npm run share:node`, `beta:node` and `release:node`
// (and build:rc:node) until a beta and a release have gone out with the Rust commands; then it is deleted.
//
// Publishes the newest test build (the workspace's target/release/bundle/nsis/aLogs_<version>_RC<n>_x64-setup.exe,
// see paths.mjs) to GitHub.
// Tester links and the public beta (B1, B2 ...) are pre-releases, never "latest": they reach only players with "Get
// beta updates" on (the beta feed, beta.json), while the site's Download button and everyone else's update check
// (latest.json) stay on the real release (release.mjs). The user's rule (2026-10-31): only a pre-release is beta-only.
//   node share.mjs --test       one fixed tester link, replaced each time:
//                               releases/download/test-build/aLogs-Test-Setup.exe
//   node share.mjs --beta       folds the newest RC into this version's one public beta, "<version> Beta"
//                               (companion-v<version>-beta): same release and link, the installer swapped and the notes
//                               replaced with the version's CHANGELOG.md section; made the first time
//   node share.mjs --beta --notes-only   only replaces the beta's notes with CHANGELOG.md's (after editing them)
//   a beta also updates the app's beta feed (update-feed.mjs), so testers get it through the app
//   add --dry-run to print what would happen, publish nothing
import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import * as paths from "./paths.mjs";
import { announcedRc } from "./rc-number.mjs";
import { betaNotes, changelogNotes, feed, feedRelease, putJson } from "./update-feed.mjs";

const REPO = "AniiLogs/aniilogs.github.io";
const mode = process.argv.includes("--beta") ? "beta" : process.argv.includes("--test") ? "test" : null;
const dryRun = process.argv.includes("--dry-run");
const notesOnly = process.argv.includes("--notes-only");
if (!mode) throw new Error("Use --test (tester link) or --beta (this version's beta).");

process.chdir(paths.appDir);                      // CHANGELOG.md and betas.json are app/'s, wherever this runs from
const version = paths.version();
const nsis = paths.nsis;
const rc = (name) => { const m = /^aLogs_(.+)_RC(\d+)_x64-setup\.exe$/u.exec(name); return m && m[1] === version ? Number(m[2]) : -1; };
const newest = (existsSync(nsis) ? readdirSync(nsis) : []).filter((name) => rc(name) >= 0).sort((a, b) => rc(b) - rc(a))[0];
if (!newest) throw new Error(`No test build of ${version} in ${nsis}: run npm run build:rc first.`);
const installer = join(nsis, newest);
// which beta this build is (B2), from the build itself (tauri-build.mjs); 0 for a build from before betas were numbered
const built_as = existsSync(paths.buildJson) ? JSON.parse(readFileSync(paths.buildJson, "utf8")) : {};
const beta = built_as.version === version && built_as.rc === rc(newest) ? built_as.beta ?? 0 : 0;
const buildName = beta ? `B${beta}` : `RC${rc(newest)}`;
// Both modes point the beta feed at this build, and the app installs a build of the same version only when its RC is
// higher than the installed one's: a build the feed already has (or passed) is refused, not published for nobody.
if (!notesOnly) {
  const feed = await announcedRc(version);
  if (feed.error) throw new Error(`Can't read the beta feed (${feed.error}): nothing published. Try again when GitHub answers.`);
  if (feed.rc != null && rc(newest) <= feed.rc) {
    throw new Error(`The beta feed already announces ${feed.announced} and this build is RC${rc(newest)} (${newest}): no app would take it. Nothing published. Build again (npm run build:rc): it takes the next number.`);
  }
}

// The GitHub login Git already uses on this PC.
const credential = execFileSync("git", ["credential", "fill"], { input: "protocol=https\nhost=github.com\n\n" }).toString();
const token = /^password=(.*)$/mu.exec(credential)?.[1]?.trim();
if (!token) throw new Error("No GitHub login found for git on this PC.");
const headers = { authorization: `Bearer ${token}`, accept: "application/vnd.github+json" };
async function github(url, options = {}) {
  const r = await fetch(url, { ...options, headers: { ...headers, ...(options.headers || {}) } });
  const text = await r.text();
  if (!r.ok && !(options.method === "DELETE" && r.status === 404)) throw new Error(`${r.status} ${url}: ${text.slice(0, 300)}`);
  return text ? JSON.parse(text) : null;
}
async function remove(release) {
  console.log(`removing ${release.tag_name} (${release.name})`);
  if (dryRun) return;
  await github(`https://api.github.com/repos/${REPO}/releases/${release.id}`, { method: "DELETE" });
  await github(`https://api.github.com/repos/${REPO}/git/refs/tags/${release.tag_name}`, { method: "DELETE" });
}

const releases = await github(`https://api.github.com/repos/${REPO}/releases?per_page=100`);
// this version's beta, and the numbered betas from before betas were folded into one (companion-v<version>-beta.N)
const betaTag = new RegExp(`^companion-v${version.replace(/\./gu, "\\.")}-beta(\\.\\d+)?$`, "u");
// tester uploads from before this script (test-<version>-rc<n>) count as tester links too
const isTest = (r) => r.tag_name === "test-build" || /^test-.+-rc\d+$/u.test(r.tag_name);
let tag, name, asset, body, stale, fold = null;
const built = `${version} ${buildName}, ${new Date().toISOString().slice(0, 10)}`;
if (mode === "test") {
  tag = "test-build"; name = `aLogs test build (${version} ${buildName})`; asset = "aLogs-Test-Setup.exe";
  body = `Test build for testers, replaced by each new one (this link always gives the newest). Not a release: ${built}.`;
  stale = releases.filter(isTest);
} else {
  const betas = releases.filter((r) => betaTag.test(r.tag_name));
  tag = `companion-v${version}-beta`; name = `aLogs ${version} ${beta ? `B${beta}` : "Beta"}`; asset = `AniiLogs-Companion-${version}-beta-Setup.exe`;
  body = `Public beta of ${version}, updated as it goes (this one: ${built}). For players with "Get beta updates" on; the site's Download button stays on the released version.\n\n${betaNotes(version, beta)}`;
  fold = betas.find((r) => r.tag_name === tag) ?? null;                 // the beta this build goes into
  stale = betas.filter((r) => r !== fold);                               // numbered betas from before go
}
body += `\n\nThe app isn't code-signed yet, so Windows may say it protected your PC: choose **More info**, then **Run anyway**.`;

if (notesOnly) {                                  // the notes alone: no build swapped, nothing removed
  if (mode !== "beta" || !fold) throw new Error("--notes-only needs --beta and an existing beta of this version.");
  const keep = /^Public beta of .*?\n\n/su.exec(fold.body || "")?.[0] ?? "";   // which build it is stays as it was
  const notes = `${keep}${betaNotes(version, beta)}\n\nThe app isn't code-signed yet, so Windows may say it protected your PC: choose **More info**, then **Run anyway**.`;
  if (!dryRun) await github(`https://api.github.com/repos/${REPO}/releases/${fold.id}`, { method: "PATCH", body: JSON.stringify({ body: notes }) });
  // the beta feed's notes too (the app's update notice shows them), the rest of beta.json as it was
  const feedRel = await feedRelease({ headers, repo: REPO });
  const feedAsset = (feedRel.assets || []).find((a) => a.name === "beta.json");
  if (feedAsset && !dryRun) {
    const current = await (await fetch(feedAsset.browser_download_url)).json();
    await putJson({ headers, repo: REPO, release: feedRel, name: "beta.json", json: { ...current, notes } });
    console.log("beta feed: notes replaced");
  }
  console.log(`${dryRun ? "[dry run] " : ""}${name}: notes replaced from CHANGELOG.md (${notes.length} characters)`);
  process.exitCode = 0;
} else {
console.log(`${dryRun ? "[dry run] " : ""}${name}${fold ? " (updated in place)" : ""}: ${installer} (${(statSync(installer).size / 1048576).toFixed(1)} MB) as ${asset}, tag ${tag}`);
if (dryRun) console.log(`--- notes ---
${body}
---`);   // what the release and the beta feed would say
for (const r of stale) await remove(r);
if (!dryRun) await publish();
}

async function publish() {
let release;
const listing = { prerelease: true, make_latest: "false" };   // beta-only: "latest" stays the real release
if (fold) {                                       // same release and link: new notes, the installer swapped
  release = await github(`https://api.github.com/repos/${REPO}/releases/${fold.id}`, { method: "PATCH", body: JSON.stringify({ name, body, ...listing }) });
  for (const a of fold.assets || []) await github(`https://api.github.com/repos/${REPO}/releases/assets/${a.id}`, { method: "DELETE" });
} else {
  release = await github(`https://api.github.com/repos/${REPO}/releases`, {
    method: "POST", body: JSON.stringify({ tag_name: tag, name, body, ...listing }),
  });
}
const uploaded = await github(`https://uploads.github.com/repos/${REPO}/releases/${release.id}/assets?name=${asset}`, {
  method: "POST", headers: { "content-type": "application/octet-stream", "content-length": String(statSync(installer).size) },
  body: readFileSync(installer),
});
// the beta feed ("Get beta updates") points at this build, tester build or public beta alike
{
  const json = feed({ version, rc: rc(newest), beta, notes: body, url: uploaded.browser_download_url, installer });
  await putJson({ headers, repo: REPO, release: await feedRelease({ headers, repo: REPO }), name: "beta.json", json });
  console.log(`beta feed: ${json.version} (${buildName})`);
}
if (mode === "beta") {                            // the next build is the next beta, with a higher RC: commit betas.json
  const betas = JSON.parse(readFileSync("betas.json", "utf8"));
  if (beta) betas[version] = Math.max(betas[version] ?? 0, beta);
  // the RC published, read by tauri-build.mjs on any PC (rc-number.mjs), so the next build there counts on from it
  betas.rc = { ...(betas.rc ?? {}), [version]: Math.max(Number(betas.rc?.[version]) || 0, rc(newest)) };
  writeFileSync("betas.json", JSON.stringify(betas, null, 2) + "\n");
  console.log(`betas.json: ${version} B${betas[version] ?? 0} (RC${betas.rc[version]}) published (commit it)`);
}
const latest = await github(`https://api.github.com/repos/${REPO}/releases/latest`).catch(() => null);
console.log(`published ${release.html_url}\ndownload  ${uploaded.browser_download_url} (${uploaded.size} bytes)\nlatest release: ${latest?.tag_name}`);
}
