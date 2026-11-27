"use client";

import { useEffect, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import ServerCard from "./server-card";
import { useDashboardStore } from "@/lib/dashboard-store";

interface ServerSnapshot {
  health: { role: string; status: string };
  readiness: { role: string; ready: boolean };
}

const servers = [
  {
    name: "Central" as const,
    url: process.env.NEXT_PUBLIC_CENTRAL_URL ?? "http://127.0.0.1:8080",
  },
  {
    name: "Edge" as const,
    url: process.env.NEXT_PUBLIC_EDGE_URL ?? "http://127.0.0.1:8081",
  },
  {
    name: "Device" as const,
    url: process.env.NEXT_PUBLIC_DEVICE_URL ?? "http://127.0.0.1:8082",
  },
];

async function fetchServer(baseUrl: string, signal: AbortSignal): Promise<ServerSnapshot> {
  const normalizedUrl = baseUrl.replace(/\/$/, "");
  const timeout = new AbortController();
  const abortFromTimeout = () => timeout.abort();
  const abortFromQuery = () => timeout.abort(signal.reason);
  signal.addEventListener("abort", abortFromQuery, { once: true });
  const timeoutId = window.setTimeout(abortFromTimeout, 8000);

  try {
    const [healthResponse, readyResponse] = await Promise.all([
      fetch(`${normalizedUrl}/health`, { signal: timeout.signal, cache: "no-store" }),
      fetch(`${normalizedUrl}/ready`, { signal: timeout.signal, cache: "no-store" }),
    ]);

    if (!healthResponse.ok || !readyResponse.ok) {
      throw new Error("A health or readiness endpoint returned an error.");
    }

    const [health, readiness] = await Promise.all([
      healthResponse.json() as Promise<{ role: string; status: string }>,
      readyResponse.json() as Promise<{ role: string; ready: boolean }>,
    ]);

    return { health, readiness };
  } finally {
    window.clearTimeout(timeoutId);
    signal.removeEventListener("abort", abortFromQuery);
  }
}

export default function Home() {
  const [browserOffline, setBrowserOffline] = useState(false);
  const setLastSyncedAt = useDashboardStore((state) => state.setLastSyncedAt);
  const lastSyncedAt = useDashboardStore((state) => state.lastSyncedAt);

  useEffect(() => {
    const syncBrowserState = () => setBrowserOffline(!navigator.onLine);
    syncBrowserState();
    window.addEventListener("online", syncBrowserState);
    window.addEventListener("offline", syncBrowserState);
    return () => {
      window.removeEventListener("online", syncBrowserState);
      window.removeEventListener("offline", syncBrowserState);
    };
  }, []);

  const central = useQuery({
    queryKey: ["server-health", "central", servers[0].url],
    queryFn: ({ signal }) => fetchServer(servers[0].url, signal),
    enabled: !browserOffline,
    refetchInterval: 15000,
  });
  const edge = useQuery({
    queryKey: ["server-health", "edge", servers[1].url],
    queryFn: ({ signal }) => fetchServer(servers[1].url, signal),
    enabled: !browserOffline,
    refetchInterval: 15000,
  });
  const device = useQuery({
    queryKey: ["server-health", "device", servers[2].url],
    queryFn: ({ signal }) => fetchServer(servers[2].url, signal),
    enabled: !browserOffline,
    refetchInterval: 15000,
  });

  const queries = [central, edge, device];

  useEffect(() => {
    if (central.isSuccess || edge.isSuccess || device.isSuccess) {
      setLastSyncedAt(new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", second: "2-digit" }));
    }
  }, [central.isSuccess, edge.isSuccess, device.isSuccess, setLastSyncedAt]);

  const healthyCount = queries.filter((query) => query.data?.readiness.ready).length;
  const errorCount = queries.filter((query) => query.isError).length;

  return (
    <main className="dashboard-shell">
      <header className="topbar">
        <div>
          <span className="brand-mark" aria-hidden="true">IIoT</span>
          <div>
            <p className="brand-kicker">Industrial operations</p>
            <h1>System overview</h1>
          </div>
        </div>
        <div className="sync-panel">
          <span className={`live-indicator ${browserOffline ? "offline" : ""}`} />
          <span>{browserOffline ? "Browser offline" : "Browser connected"}</span>
          <span className="sync-divider" />
          <span>Last check {lastSyncedAt ?? "—"}</span>
        </div>
      </header>

      <section className="summary-grid" aria-label="System summary">
        <div className="summary-card">
          <span>Ready servers</span>
          <strong>{browserOffline ? "—" : `${healthyCount} / 3`}</strong>
        </div>
        <div className="summary-card">
          <span>Connection issues</span>
          <strong>{browserOffline ? "All disconnected" : errorCount === 0 ? "None" : errorCount}</strong>
        </div>
        <div className="summary-card contract-summary">
          <span>Event contract</span>
          <strong>Schema v1</strong>
        </div>
      </section>

      <section className="server-grid" aria-label="Server health">
        {servers.map((server, index) => {
          const query = queries[index];
          return (
            <ServerCard
              key={server.name}
              name={server.name}
              url={server.url}
              snapshot={query.data}
              isLoading={query.isLoading}
              isFetching={query.isFetching}
              isError={query.isError}
              browserOffline={browserOffline}
              onRetry={() => void query.refetch()}
            />
          );
        })}
      </section>

      <section className="contract-card" aria-labelledby="contract-title">
        <div className="contract-heading">
          <div>
            <span className="eyebrow">Shared contract</span>
            <h2 id="contract-title">EventEnvelope</h2>
          </div>
          <span className="contract-status"><span className="status-dot" />Defined in shared-types</span>
        </div>
        <div className="contract-fields" aria-label="EventEnvelope fields">
          {["event_id", "schema_version", "source", "aggregate_id", "sequence", "occurred_at", "correlation_id", "payload_type"].map((field) => (
            <code key={field}>{field}</code>
          ))}
        </div>
      </section>
    </main>
  );
}
