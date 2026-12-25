import React from "react";
import ReactDOM from "react-dom/client";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { error as logError } from "@tauri-apps/plugin-log";
import { setUiLanguage } from "@/api/commands";
import { language, t } from "@/i18n";
import { CrashNotice } from "@/components/error/CrashNotice";
import { ErrorBoundary } from "@/components/error/ErrorBoundary";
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
        <ErrorBoundary
          area="App"
          fallback={() => (
            <CrashNotice
              title={t.crash.title}
              text={t.crash.text}
              actionLabel={t.crash.reload}
              onAction={() => window.location.reload()}
            />
          )}
        >
          <App />
        </ErrorBoundary>
        <Toaster position="bottom-right" />
      </TooltipProvider>
    </QueryClientProvider>
  </React.StrictMode>,
);
