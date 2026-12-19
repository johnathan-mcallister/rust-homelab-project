import type { ServiceSummary } from "./types.ts";

const service: ServiceSummary = {
  name: "rust-homelab",
  version: "0.1.0",
  status: "healthy",
};

export function renderServiceSummary(summary: ServiceSummary): string {
  return `${summary.name} ${summary.version} — ${summary.status}`;
}

const root = document.querySelector<HTMLElement>("#app");
if (root) {
  root.textContent = renderServiceSummary(service);
}
