/**
 * GitHub Release metnini CHANGELOG.md'den üretir ve ekrana yazar.
 *
 *   node scripts/release-notes.mjs            Cargo.toml'daki sürüm için
 *   node scripts/release-notes.mjs v0.1.0     ayrıca etiketin sürümle aynı olduğunu denetler
 */
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..");
const INSTALL_GUIDE = "https://github.com/Ardaa24/PIRIL#indirme-ve-kurulum";

const readText = (path) => readFileSync(join(ROOT, path), "utf8").replace(/\r\n/g, "\n");

function currentVersion() {
  const match = readText("src-tauri/Cargo.toml").match(/^version = "([^"]+)"$/m);
  if (!match) throw new Error("Cargo.toml içinde sürüm bulunamadı.");
  return match[1];
}

/** Sürümün başlığı ile bir sonraki sürüm başlığı arasındaki metin. */
function changelogSection(version) {
  const sections = readText("CHANGELOG.md").split(/^## /m).slice(1);
  const section = sections.find((text) => text.startsWith(`[${version}]`));
  if (!section) throw new Error(`CHANGELOG.md içinde ${version} bölümü yok.`);
  return section.slice(section.indexOf("\n")).trim();
}

const version = currentVersion();
const tag = process.argv[2];
if (tag && tag !== `v${version}`) {
  throw new Error(`Etiket (${tag}) ile Cargo.toml sürümü (${version}) aynı değil.`);
}

console.log(`${changelogSection(version)}

---

**Kurulum:** \`Piril_${version}_x64-setup.exe\` dosyasını indirip çalıştırın. Dosya dijital olarak imzalı olmadığı için Windows SmartScreen uyarı gösterebilir; ne yapacağınız [README'de](${INSTALL_GUIDE}) yazıyor. Dosyanın özeti \`SHA256SUMS.txt\` içindedir.

**Install:** download and run \`Piril_${version}_x64-setup.exe\`. It is not code signed, so Windows SmartScreen may show a warning. Its checksum is in \`SHA256SUMS.txt\`.`);
