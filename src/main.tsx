import React from "react";
import ReactDOM from "react-dom/client";
import "@fontsource-variable/inter";
import "@fontsource-variable/sora";
import "./styles/globals.css";
import App from "./App";
import { ErrorBoundary } from "./components/ErrorBoundary";

type DebugWindow = Window & { __eclatErrors?: string[] };

if (import.meta.env.DEV) {
  const debugWindow = window as DebugWindow;
  debugWindow.__eclatErrors = [];
  window.addEventListener("error", (event) => {
    debugWindow.__eclatErrors?.push(
      `error: ${event.error?.stack ?? event.message}`,
    );
  });
  window.addEventListener("unhandledrejection", (event) => {
    const reason = event.reason as { stack?: string } | undefined;
    debugWindow.__eclatErrors?.push(
      `rejection: ${reason?.stack ?? String(event.reason)}`,
    );
  });
}

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <ErrorBoundary>
      <App />
    </ErrorBoundary>
  </React.StrictMode>,
);
