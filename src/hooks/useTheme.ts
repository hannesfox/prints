import { useEffect, useSyncExternalStore } from "react";
import type { Theme } from "@/api/types";
import { useSettings } from "./useSettings";

const media = () => window.matchMedia("(prefers-color-scheme: dark)");

function subscribe(onChange: () => void) {
  const m = media();
  m.addEventListener("change", onChange);
  return () => m.removeEventListener("change", onChange);
}

function useSystemDark(): boolean {
  return useSyncExternalStore(subscribe, () => media().matches);
}

export function resolveTheme(theme: Theme, systemDark: boolean): "light" | "dark" {
  if (theme === "system") return systemDark ? "dark" : "light";
  return theme;
}

/** Tatsächlich aktives Farbschema („system“ aufgelöst). */
export function useResolvedTheme(): "light" | "dark" {
  const { data } = useSettings();
  return resolveTheme(data?.theme ?? "system", useSystemDark());
}

/** Setzt die Klasse `dark` auf <html>. Einmal in der App-Wurzel verwenden. */
export function useApplyTheme() {
  const resolved = useResolvedTheme();
  useEffect(() => {
    const root = document.documentElement;
    root.classList.toggle("dark", resolved === "dark");
    root.style.colorScheme = resolved;
  }, [resolved]);
}
