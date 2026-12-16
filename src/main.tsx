import React from "react";
import ReactDOM from "react-dom/client";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { error as logError } from "@tauri-apps/plugin-log";
import { setUiLanguage } from "@/api/commands";
import { language } from "@/i18n";
import { Toaster } from "@/components/ui/sonner";
import { TooltipProvider } from "@/components/ui/tooltip";
import App from "./App";
import "./styles/globals.css";

// Oberflächensprache: für Screenreader/Silbentrennung und das Tray-Menü
document.documentElement.lang = language;
void setUiLanguage(language).catch(() => {});

// Von der Content-Security-Policy blockierte Inhalte im App-Log festhalten.
document.addEventListener("securitypolicyviolation", (e) => {
  void logError(`CSP blockiert: ${e.effectiveDirective} ${e.blockedURI || "(inline)"}`);
});

const queryClient = new QueryClient({
  defaultOptions: {
    // Daten kommen lokal vom Backend; Aktualisierung über Events statt Polling.
    queries: { staleTime: Infinity, refetchOnWindowFocus: false, retry: false },
  },
});

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <QueryClientProvider client={queryClient}>
      <TooltipProvider delayDuration={400}>
        <App />
        <Toaster position="bottom-right" />
      </TooltipProvider>
    </QueryClientProvider>
  </React.StrictMode>,
);
