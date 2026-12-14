import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
    cpSync, existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync,
    realpathSync, renameSync, rmSync, statSync, writeFileSync,
} from "node:fs";
import { homedir } from "node:os";
import { delimiter, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = realpathSync(fileURLToPath(new URL("..", import.meta.url)));
const toolchain = "1.92.0";
const target = "wasm32-unknown-unknown";
const maxAssetBytes = 25 * 1024 * 1024;
const buildRoot = join(root, "target");
const site = join(buildRoot, "cloudflare-site");

function run(command, args, { capture = false, env = process.env } = {}) {
    const result = spawnSync(command, args, {
        cwd: root,
        env,
        encoding: "utf8",
        stdio: capture ? ["ignore", "pipe", "inherit"] : "inherit",
    });
    if (result.error) throw result.error;
    if (result.status !== 0) {
        throw new Error(`${command} ${args.join(" ")} failed (${result.signal ?? result.status})`);
    }
    return result.stdout;
}

function hash(bytes) {
    return createHash("sha256").update(bytes).digest("hex").slice(0, 20);
}

function rustEnvironment() {
    const cargoHome = process.env.CARGO_HOME || join(homedir(), ".cargo");
    const paths = [join(cargoHome, "bin"), process.env.PATH].filter(Boolean);
    const env = { ...process.env, PATH: paths.join(delimiter) };
    if (process.platform !== "win32") {
        run("bash", ["tools/build-cloudflare.sh", toolchain], { env });
        env.RUSTUP_TOOLCHAIN = toolchain;
    }
    return env;
}

function bindgenCli(env) {
    const lock = readFileSync(join(root, "Cargo.lock"), "utf8");
    const versions = [...lock.matchAll(/^name = "wasm-bindgen"\r?\nversion = "([0-9.]+)"$/gm)];
    if (versions.length !== 1) throw new Error("Expected one wasm-bindgen version in Cargo.lock.");
    const [, version] = versions[0];
    const installed = spawnSync("wasm-bindgen", ["--version"], { encoding: "utf8", env });
    if (installed.stdout?.trim() === `wasm-bindgen ${version}`) {
        return "wasm-bindgen";
    }

    const tools = join(buildRoot, "cloudflare-tools", version);
    const executable = join(tools, "bin", process.platform === "win32" ? "wasm-bindgen.exe" : "wasm-bindgen");
    if (!existsSync(executable)) {
        run("cargo", ["install", "wasm-bindgen-cli", "--locked", "--version", version, "--root", tools], { env });
    }
    return executable;
}

function writeVoiceClips(bank, directory) {
    if (bank.length < 4) throw new Error("Incomplete VOICEVOX bank header.");
    const endOfIndex = 4 + bank.readUInt32LE(0);
    if (endOfIndex >= bank.length) throw new Error("Incomplete VOICEVOX bank index.");
    const index = bank.subarray(4, endOfIndex).toString("utf8").trimEnd();
    const payload = bank.subarray(endOfIndex);
    mkdirSync(directory, { recursive: true });

    const keys = new Set();
    for (const line of index.split("\n")) {
        const entry = /^([a-z0-9][a-z0-9_.]*)\t(\d+)\t(\d+)$/.exec(line);
        if (!entry) throw new Error(`Invalid VOICEVOX bank row: ${line}`);
        const [, key, offsetText, lengthText] = entry;
        const offset = Number(offsetText);
        const length = Number(lengthText);
        if (keys.has(key) || length <= 0 || offset + length > payload.length) {
            throw new Error(`Invalid VOICEVOX bank clip: ${key}`);
        }
        keys.add(key);
        writeFileSync(join(directory, `${key}.mp3`), payload.subarray(offset, offset + length));
    }
    return keys.size;
}

function checkSizes(directory) {
    for (const entry of readdirSync(directory, { recursive: true, withFileTypes: true })) {
        if (!entry.isFile()) continue;
        const file = join(entry.parentPath, entry.name);
        const bytes = statSync(file).size;
        if (bytes > maxAssetBytes) {
            throw new Error(`${file} is ${bytes} bytes. Cloudflare permits 25 MiB per asset.`);
        }
    }
}

function build() {
    mkdirSync(buildRoot, { recursive: true });
    if (realpathSync(buildRoot) !== buildRoot) {
        throw new Error("Expected the build directory inside the project.");
    }

    const bank = readFileSync(join(root, "assets", "audio", "voice_guides.bin"));
    const voiceDirectory = `audio/${hash(bank)}`;
    const env = rustEnvironment();
    run("rustup", ["target", "add", target], { env });
    const bindgen = bindgenCli(env);
    run("cargo", [
        "build", "--locked", "--release", "--target", target, "--package", "web-app", "--features", "external-voice",
    ], {
        env: { ...env, WEB_GUIDE_DIRECTORY: voiceDirectory },
    });

    const metadata = JSON.parse(run("cargo", ["metadata", "--locked", "--no-deps", "--format-version", "1"], { capture: true, env }));
    const wasm = join(metadata.target_directory, target, "release", "web-app.wasm");
    const appDirectory = `app/${hash(readFileSync(wasm))}`;
    const staging = mkdtempSync(join(buildRoot, "cloudflare-staging-"));
    try {
        const output = join(staging, appDirectory);
        mkdirSync(output, { recursive: true });
        run(bindgen, ["--target", "web", "--out-dir", output, "--out-name", "game", "--no-typescript", wasm], { env });

        const template = readFileSync(join(root, "index.html"), "utf8");
        const trunkEntry = /<link\b[^>]*\bdata-trunk\b[^>]*\brel="rust"[^>]*>/;
        if (!trunkEntry.test(template)) throw new Error("The Rust entry is missing from index.html.");
        const trunkIcons = /[ \t]*<link\b[^>]*\bdata-trunk\b[^>]*\brel="copy-dir"[^>]*>\r?\n/;
        if (!trunkIcons.test(template)) throw new Error("The icon entry is missing from index.html.");
        cpSync(join(root, "assets", "icons"), join(staging, "icons"), { recursive: true });
        writeFileSync(join(staging, "index.html"), template.replace(trunkIcons, "").replace(trunkEntry, `<script type="module">
        import("./${appDirectory}/game.js")
            .then(({ default: init }) => init())
            .catch((error) => {
                console.error(error);
                document.body.textContent = "ゲームを よみこめなかったよ。ページを ひらきなおしてね。";
            });
    </script>`));
        writeFileSync(join(staging, "_headers"), `/
  Cache-Control: no-cache
/index.html
  Cache-Control: no-cache
/app/*
  Cache-Control: public, max-age=31536000, immutable
/audio/*
  Cache-Control: public, max-age=31536000, immutable
`);

        const clips = writeVoiceClips(bank, join(staging, voiceDirectory));
        checkSizes(staging);
        const size = statSync(join(output, "game_bg.wasm")).size;
        const oldSite = existsSync(site) && lstatSync(site);
        if (oldSite && !oldSite.isDirectory()) throw new Error("Unexpected Cloudflare output path.");
        rmSync(site, { recursive: true, force: true });
        renameSync(staging, site);
        console.log(`Built ${site} (${(size / 1024 ** 2).toFixed(2)} MiB Wasm, ${clips} voice clips).`);
    } finally {
        rmSync(staging, { recursive: true, force: true });
    }
}

build();
