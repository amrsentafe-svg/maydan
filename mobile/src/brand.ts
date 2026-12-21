import brand from "../brand.config.json";
import logoUrl from "./assets/logo.svg";

const root = document.documentElement;
root.style.setProperty("--color-primary", brand.colors.primary);
root.style.setProperty("--color-secondary", brand.colors.secondary);
root.style.setProperty("--color-accent", brand.colors.accent);
root.style.setProperty("--color-error", brand.colors.error);
root.style.setProperty("--color-background", brand.colors.background);
root.style.setProperty("--color-text", brand.colors.text);

const brandLogo = logoUrl;

export { brand, brandLogo };
