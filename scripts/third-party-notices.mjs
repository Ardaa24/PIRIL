/**
 * THIRD-PARTY-NOTICES.txt dosyasını üretir: dağıtılan programa giren Rust ve npm
 * paketlerinin adları, kaynakları ve lisans metinleri.
 *
 *   npm run notices            dosyayı yeniden yazar
 *   npm run notices -- --check yalnızca güncel mi diye bakar (CI bunu kullanır)
 *
 * İnternete çıkmaz; metinler cargo ve npm'in indirdiği paketlerden okunur.
 */
import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..");
const OUTPUT = join(ROOT, "THIRD-PARTY-NOTICES.txt");
const EXTRA_LICENSES = join(ROOT, "scripts", "licenses");
const TARGET = "x86_64-pc-windows-msvc";
const LICENSE_FILE = /^(licen[cs]e|copying|copyright|notice|unlicense)/i;
const SEPARATOR = "=".repeat(80);

/** Derlenen arayüze giren npm paketleri. Vue'nun derleyicisi programa girmez. */
const BUNDLED_NPM_PACKAGES = [
  "@fontsource-variable/onest",
  "@tauri-apps/api",
  "@vue/reactivity",
  "@vue/runtime-core",
  "@vue/runtime-dom",
  "@vue/shared",
  "vue",
];

/** Paketinde lisans dosyası bulunmayanlar: aynı projenin ya da aynı lisansın metni. */
const LICENSE_FROM_PACKAGE = { "alloc-stdlib": "alloc-no-stdlib", selectors: "cssparser" };
const LICENSE_FROM_FILE = {
  "webview2-com": "webview2-rs.txt",
  "webview2-com-sys": "webview2-rs.txt",
};

/** Paket listesinde görünmeyen ama programın içine giren parçalar. */
const EXTRA_COMPONENTS = [
  {
    name: "Rust standard library",
    license: "MIT OR Apache-2.0",
    source: "https://github.com/rust-lang/rust",
    texts: [readText(join(EXTRA_LICENSES, "rust-std.txt"))],
  },
  {
    name: "Microsoft WebView2 Loader",
    license: "BSD-3-Clause",
    source: "https://www.nuget.org/packages/Microsoft.Web.WebView2",
    texts: [readText(join(EXTRA_LICENSES, "webview2-loader.txt"))],
  },
];

function readText(path) {
  return readFileSync(path, "utf8")
    .replace(/^\uFEFF/, "")
    .replace(/\r\n?/g, "\n")
    .replace(/[ \t]+$/gm, "")
    .replace(/^\n+|\n+$/g, "");
}

/** Lisans seçenekliyse ("MIT OR Apache-2.0") ve MIT metni ayrıysa yalnızca onu alır. */
function pickLicenseFiles(files, license) {
  const offersMit = !/\bAND\b/.test(license) && license.split(/\s+OR\s+|\s*\/\s*/).includes("MIT");
  const mitFiles = files.filter((file) => /mit/i.test(file));
  return offersMit && mitFiles.length > 0 ? mitFiles : files;
}

function readLicenseTexts(directory, license) {
  const files = readdirSync(directory, { withFileTypes: true })
    .filter((entry) => entry.isFile() && LICENSE_FILE.test(entry.name))
    .filter((entry) => !entry.name.endsWith(".spdx"))
    .map((entry) => entry.name)
    .sort();
  return pickLicenseFiles(files, license).map((file) => readText(join(directory, file)));
}

/** Programa giren Rust paketleri: derleme araçları, testler ve makrolar dışarıda kalır. */
function shippedCrates() {
  const metadata = JSON.parse(
    execFileSync(
      "cargo",
      ["metadata", "--format-version", "1", "--locked", "--filter-platform", TARGET],
      { cwd: join(ROOT, "src-tauri"), encoding: "utf8", maxBuffer: 256 * 1024 * 1024 },
    ),
  );
  const packages = new Map(metadata.packages.map((item) => [item.id, item]));
  const nodes = new Map(metadata.resolve.nodes.map((node) => [node.id, node]));
  const isMacro = (id) => packages.get(id).targets.some((t) => t.kind.includes("proc-macro"));

  const visited = new Set();
  const queue = [metadata.resolve.root];
  while (queue.length > 0) {
    const id = queue.pop();
    if (visited.has(id)) continue;
    visited.add(id);
    for (const dependency of nodes.get(id).deps) {
      const isNormal = dependency.dep_kinds.some(({ kind }) => kind === null);
      if (isNormal && !isMacro(dependency.pkg)) queue.push(dependency.pkg);
    }
  }
  visited.delete(metadata.resolve.root);
  return [...visited].map((id) => packages.get(id));
}

function rustComponents() {
  const crates = shippedCrates();
  const directoryOf = (crate) => dirname(crate.manifest_path);

  return crates.map((crate) => {
    let texts = readLicenseTexts(directoryOf(crate), crate.license ?? "");
    if (texts.length === 0 && crate.name in LICENSE_FROM_FILE) {
      texts = [readText(join(EXTRA_LICENSES, LICENSE_FROM_FILE[crate.name]))];
    }
    if (texts.length === 0 && crate.name in LICENSE_FROM_PACKAGE) {
      const other = crates.find(({ name }) => name === LICENSE_FROM_PACKAGE[crate.name]);
      if (other) texts = readLicenseTexts(directoryOf(other), crate.license);
    }
    return {
      name: `${crate.name} ${crate.version}`,
      license: crate.license,
      source: `https://crates.io/crates/${crate.name}/${crate.version}`,
      texts,
    };
  });
}

function npmComponents() {
  const readPackage = (path) => JSON.parse(readFileSync(join(path, "package.json"), "utf8"));
  const unlisted = Object.keys(readPackage(ROOT).dependencies).filter(
    (name) => !BUNDLED_NPM_PACKAGES.includes(name),
  );
  if (unlisted.length > 0) {
    throw new Error(`BUNDLED_NPM_PACKAGES listesine ekle: ${unlisted.join(", ")}`);
  }

  return BUNDLED_NPM_PACKAGES.map((name) => {
    const directory = join(ROOT, "node_modules", name);
    const { version, license } = readPackage(directory);
    return {
      name: `${name} ${version}`,
      license,
      source: `https://www.npmjs.com/package/${name}/v/${version}`,
      texts: readLicenseTexts(directory, license),
    };
  });
}

/** Aynı metni paylaşan paketler tek başlık altında toplanır; dosya çok küçülür. */
function groupByText(components) {
  const groups = new Map();
  for (const component of components) {
    if (!component.license || component.texts.length === 0) {
      throw new Error(`Lisans bilgisi bulunamadı: ${component.name}`);
    }
    const text = component.texts.join("\n\n---\n\n");
    const key = text.replace(/\s+/g, " ");
    const group = groups.get(key) ?? { text, members: [] };
    group.members.push(component);
    groups.set(key, group);
  }
  return [...groups.values()];
}

function render(components) {
  const sorted = [...components].sort((a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0));
  const sections = groupByText(sorted).map(({ text, members }) => {
    const list = members.map((m) => `- ${m.name} (${m.license})\n  ${m.source}`).join("\n");
    return `${SEPARATOR}\n${list}\n\n${text}\n`;
  });
  const header = [
    "Pırıl - Üçüncü taraf lisans bildirimleri / Third-party notices",
    "",
    "Pırıl MIT lisanslıdır ve aşağıdaki açık kaynak bileşenleri içerir.",
    "Pırıl is MIT licensed and includes the open source components below.",
    "",
    "Bu dosya otomatik üretilir / This file is generated: npm run notices",
    "",
  ].join("\n");
  return `${header}\n${sections.join("\n")}`;
}

const components = [...rustComponents(), ...npmComponents(), ...EXTRA_COMPONENTS];
const content = render(components);

if (process.argv.includes("--check")) {
  const current = existsSync(OUTPUT) ? readFileSync(OUTPUT, "utf8").replace(/\r\n/g, "\n") : "";
  if (current !== content) {
    console.error("THIRD-PARTY-NOTICES.txt güncel değil. Yenilemek için: npm run notices");
    process.exit(1);
  }
  console.log("THIRD-PARTY-NOTICES.txt güncel.");
} else {
  writeFileSync(OUTPUT, content);
  console.log(`THIRD-PARTY-NOTICES.txt yazıldı: ${components.length} bileşen.`);
}
