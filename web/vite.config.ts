import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

// The page is built into web/dist, which the window compiles in and `gulliver-bench serve` reads. Its files are
// named from where the page is, so that it works from Tauri's own address as well as from a server's root.
// In development (`npm run dev`) the page comes from Vite and the commands from `gulliver-bench serve` on 8796.
export default defineConfig({
  base: "./",
  plugins: [react()],
  server: { proxy: { "/call": "http://127.0.0.1:8796" } },
});
