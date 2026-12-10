import { execFile } from "node:child_process";
import { readFileSync } from "node:fs";
import path from "node:path";
import { defineConfig, type Plugin } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";

const repoRoot = path.resolve(import.meta.dirname, "../..");

/** Vite under WSL: use the Windows toolchain, which shares the Tauri build cache and is far faster on /mnt/c. */
const isWsl = process.platform === "linux" && /microsoft/i.test(readFileSync("/proc/version", "utf8"));

const DUMP_MAP_ARGS = ["run", "--quiet", "-p", "sim", "--bin", "dump_map"];
const DUMP_MAP_TIMEOUT_MS = 5 * 60 * 1000;

/**
 * Browser-only dev mode: outside Tauri the UI fetches `/__sim/map`, which runs the sim's
 * `dump_map` binary (compiles only the `sim` crate, not the Tauri app). It runs on every
 * request, so edits to `assets/map/*.ron` or `src/sim` show up on a page reload.
 */
const simDevApi = (): Plugin => {
  let inFlight: Promise<string> | null = null;

  // Requests that arrive while a run is going share it (React StrictMode asks twice).
  const dumpMap = (log: (msg: string) => void) => {
    inFlight ??= new Promise<string>((resolve, reject) => {
      const started = Date.now();
      log("running sim dump_map… (compiles the sim crate if it changed)");
      const [cmd, args] = isWsl ? ["cmd.exe", ["/c", "cargo", ...DUMP_MAP_ARGS]] : ["cargo", DUMP_MAP_ARGS];
      execFile(cmd, args, { cwd: repoRoot, maxBuffer: 64 * 1024 * 1024, timeout: DUMP_MAP_TIMEOUT_MS }, (error, stdout, stderr) => {
        const secs = ((Date.now() - started) / 1000).toFixed(1);
        if (error) {
          const reason = error.killed ? `timed out after ${DUMP_MAP_TIMEOUT_MS / 1000}s` : stderr.trim() || error.message;
          log(`dump_map failed after ${secs}s: ${reason}`);
          reject(new Error(reason));
        } else {
          log(`map ready in ${secs}s`);
          resolve(stdout);
        }
      });
    }).finally(() => {
      inFlight = null;
    });
    return inFlight;
  };

  return {
    name: "sim-dev-api",
    apply: "serve",
    configureServer(server) {
      const log = (msg: string) => server.config.logger.info(`[sim] ${msg}`, { timestamp: true });

      // Warm the build now, so the first page load doesn't wait on a compile.
      dumpMap(log).catch(() => {});

      server.middlewares.use("/__sim/map", (_req, res) => {
        dumpMap(log).then(
          (json) => {
            res.setHeader("Content-Type", "application/json");
            res.end(json);
          },
          (e: Error) => {
            res.statusCode = 500;
            res.setHeader("Content-Type", "text/plain; charset=utf-8");
            res.end(e.message);
          },
        );
      });
    },
  };
};

// Tauri expects a fixed dev port (see src/tauri/tauri.conf.json → build.devUrl).
export default defineConfig({
  plugins: [react(), tailwindcss(), simDevApi()],
  resolve: {
    alias: { "@": path.resolve(import.meta.dirname, "./src") },
  },
  clearScreen: false,
  server: { port: 5173, strictPort: true },
});
