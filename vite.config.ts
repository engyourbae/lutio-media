import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// Tauri 2 requires clearScreen: false and strictPort on localhost:1420 during desktop dev.
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: {
      ignored: ["**/src-tauri/**", "**/crates/**", "**/target/**"],
    },
  },
  envPrefix: ["VITE_"],
  build: {
    target: ["es2022", "chrome109", "safari15"],
    minify: "esbuild",
    sourcemap: false,
    rollupOptions: {
      output: {
        manualChunks: {
          react: ["react", "react-dom"],
          icons: ["lucide-react"],
        },
      },
    },
  },
});
