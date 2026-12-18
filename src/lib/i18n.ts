import type { Language } from "../types/domain";

const EN = {
  tagline: "One Hub. All Your Entertainment.",
  navHome: "Home",
  navDiscover: "Discover",
  navSearch: "Search",
  navLibrary: "My Library",
  navHistory: "History",
  navSettings: "Settings",
  navServices: "Services",
  searchPlaceholder: "Search YouTube, Spotify, or SoundCloud...",
  resolvePlaceholder: "Paste an official YouTube, Spotify, or SoundCloud HTTPS URL...",
  resolveBtn: "Open / Embed",
  openExternal: "Open externally",
  saveFavorite: "Save",
  savedFavorite: "Saved",
  remove: "Remove",
  emptyLibrary: "No saved items yet. Paste an official link or search to add media.",
  emptyHistory: "Your recent activity and search history will appear here.",
  offlineBanner: "You are offline. Local library and settings remain available; external embeds require internet.",
  clearHistory: "Clear History",
  clearCache: "Clear Cache",
  exportSettings: "Export Settings",
  importSettings: "Import Settings",
  runHealthCheck: "Check Service Health",
  disclosureTitle: "Ad & Privacy Transparency",
};

export type I18nKey = keyof typeof EN;

const ID: Record<I18nKey, string> = {
  tagline: "Satu Hub. Semua Hiburanmu.",
  navHome: "Beranda",
  navDiscover: "Jelajah",
  navSearch: "Cari",
  navLibrary: "Pustaka",
  navHistory: "Riwayat",
  navSettings: "Pengaturan",
  navServices: "Layanan",
  searchPlaceholder: "Cari di YouTube, Spotify, atau SoundCloud...",
  resolvePlaceholder: "Tempel URL HTTPS resmi YouTube, Spotify, atau SoundCloud...",
  resolveBtn: "Buka / Sematkan",
  openExternal: "Buka eksternal",
  saveFavorite: "Simpan",
  savedFavorite: "Tersimpan",
  remove: "Hapus",
  emptyLibrary: "Belum ada item tersimpan. Tempel tautan resmi atau cari untuk menambahkan media.",
  emptyHistory: "Aktivitas terbaru dan riwayat pencarian akan tampil di sini.",
  offlineBanner: "Anda sedang luring. Pustaka dan pengaturan lokal tetap tersedia; embed eksternal membutuhkan internet.",
  clearHistory: "Hapus Riwayat",
  clearCache: "Bersihkan Cache",
  exportSettings: "Ekspor Pengaturan",
  importSettings: "Impor Pengaturan",
  runHealthCheck: "Cek Status Layanan",
  disclosureTitle: "Transparansi Iklan & Privasi",
};

export function t(lang: Language, key: I18nKey): string {
  return lang === "id" ? ID[key] : EN[key];
}
