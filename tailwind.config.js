/** @type {import('tailwindcss').Config} */
export default {
  content: ["./index.html", "./src/**/*.{ts,tsx}"],
  theme: {
    extend: {
      colors: {
        lutio: {
          bg: "#101014",
          surface: "#19191F",
          surfaceAlt: "#22222A",
          border: "#2E2931",
          burgundy: "var(--lutio-accent, #592334)",
          burgundyHover: "var(--lutio-accent-hover, #6F2D42)",
          rose: "var(--lutio-accent-soft, #B66B82)",
          text: "#F5F2F3",
          muted: "#A7A0A4",
        },
      },
      fontFamily: {
        sans: [
          "Inter",
          "Segoe UI",
          "system-ui",
          "-apple-system",
          "BlinkMacSystemFont",
          "sans-serif",
        ],
      },
      boxShadow: {
        subtle: "0 8px 24px rgba(0, 0, 0, 0.32)",
      },
    },
  },
  plugins: [],
};
