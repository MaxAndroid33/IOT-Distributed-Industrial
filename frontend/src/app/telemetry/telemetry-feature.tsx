"use client";

import { useEffect, useState } from "react";

import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Badge } from "@/components/ui/badge";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Separator } from "@/components/ui/separator";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";

export type TelemetryView = "ready" | "loading" | "error" | "offline";

interface TelemetryRow {
  sensor_id: string;
  device_id: string;
  value: number;
  unit: string;
  quality: string;
  sequence: number;
  sampled_at_ms: number;
}

const ranges = ["1 hour", "6 hours", "24 hours", "7 days"];

export default function TelemetryFeature({ view = "ready" }: { view?: TelemetryView }) {
  const [browserOffline, setBrowserOffline] = useState(false);
  const [reconnecting, setReconnecting] = useState(false);
  const [range, setRange] = useState("1 hour");
  const [rows, setRows] = useState<TelemetryRow[]>([]);
  const [liveLoading, setLiveLoading] = useState(view === "ready");
  const [liveError, setLiveError] = useState(view === "error");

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

  useEffect(() => {
    if (view !== "ready" || browserOffline) return;

    const controller = new AbortController();
    fetch("http://127.0.0.1:8081/telemetry?tenant_id=11111111-1111-1111-1111-111111111111&device_id=44444444-4444-4444-4444-444444444444&sensor_id=55555555-5555-5555-5555-555555555555&limit=100", {
      signal: controller.signal,
      cache: "no-store",
    })
      .then((response) => {
        if (!response.ok) throw new Error("Telemetry API returned an error");
        return response.json() as Promise<TelemetryRow[]>;
      })
      .then((data) => setRows(data))
      .catch((error: unknown) => {
        if (error instanceof DOMException && error.name === "AbortError") return;
        setLiveError(true);
      })
      .finally(() => setLiveLoading(false));

    return () => controller.abort();
  }, [browserOffline, view]);

  const effectiveOffline = browserOffline || view === "offline";

  const reconnect = () => {
    setReconnecting(true);
    window.setTimeout(() => setReconnecting(false), 900);
  };

  return (
    <main className="dashboard-shell telemetry-shell">
      <header className="topbar telemetry-topbar">
        <div>
          <span className="brand-mark" aria-hidden="true">TEL</span>
          <div>
            <p className="brand-kicker">Industrial operations</p>
            <h1>Telemetry</h1>
          </div>
        </div>
        <div className="sync-panel">
          <span className={`live-indicator ${effectiveOffline ? "offline" : ""}`} />
          <span>{reconnecting ? "Reconnecting" : effectiveOffline ? "Browser offline" : liveError ? "API error" : liveLoading ? "Loading live data" : "Live Edge API"}</span>
          <Separator orientation="vertical" className="sync-divider" />
          <Badge variant="outline" className="simulation-badge">Live device data</Badge>
        </div>
      </header>

      {effectiveOffline && (
        <Alert className="telemetry-alert">
          <AlertTitle>Offline preview</AlertTitle>
          <AlertDescription>Browser connectivity is unavailable. Simulated readings remain visible; no live data is being received.</AlertDescription>
        </Alert>
      )}

      {(view === "error" || liveError) && !effectiveOffline && (
        <Alert variant="destructive" className="telemetry-alert">
          <AlertTitle>Telemetry unavailable</AlertTitle>
          <AlertDescription>The telemetry endpoint could not be reached. Retry after the transport is configured.</AlertDescription>
        </Alert>
      )}

      {reconnecting && (
        <Alert className="telemetry-alert">
          <AlertTitle>Reconnecting</AlertTitle>
          <AlertDescription>Waiting to resynchronize telemetry data. This is a simulated state.</AlertDescription>
        </Alert>
      )}

      <section className="telemetry-summary" aria-label="Telemetry summary">
        <Card className="telemetry-stat"><CardContent><span>Latest reading</span><strong>{view === "loading" || liveLoading ? "—" : rows[0] ? new Date(rows[0].sampled_at_ms).toLocaleTimeString() : "No data"}</strong><small>{view === "loading" || liveLoading ? "Loading preview" : rows[0] ? "Edge persisted sample" : "Waiting for sample"}</small></CardContent></Card>
        <Card className="telemetry-stat"><CardContent><span>Sensors in view</span><strong>{liveLoading ? "—" : new Set(rows.map((row) => row.sensor_id)).size}</strong><small>Edge telemetry projection</small></CardContent></Card>
        <Card className="telemetry-stat"><CardContent><span>Transport</span><strong>Edge API</strong><small>{liveError ? "Unavailable" : "Live NATS/SQLx pipeline"}</small></CardContent></Card>
      </section>

      <section className="telemetry-grid">
        <Card className="readings-card">
          <CardHeader className="telemetry-card-header">
            <div>
              <p className="eyebrow">Live view</p>
              <CardTitle>Current readings</CardTitle>
            </div>
            <Badge variant="outline" className="telemetry-state-badge">
              {effectiveOffline ? "Offline" : view === "loading" || liveLoading ? "Loading" : view === "error" || liveError ? "Error" : "Live"}
            </Badge>
          </CardHeader>
          <CardContent className="telemetry-card-content">
            {view === "loading" || liveLoading ? (
              <div className="telemetry-loading" role="status" aria-label="Loading telemetry">
                {[1, 2, 3, 4].map((item) => <div className="skeleton-row" key={item} />)}
              </div>
            ) : (
              <Table>
                <TableHeader>
                  <TableRow><TableHead>Sensor</TableHead><TableHead>Device</TableHead><TableHead>Value</TableHead><TableHead>Trend</TableHead><TableHead>Updated</TableHead></TableRow>
                </TableHeader>
                <TableBody>
                  {rows.map((reading) => (
                    <TableRow key={`${reading.sensor_id}-${reading.sequence}`}><TableCell><code>{reading.sensor_id}</code></TableCell><TableCell><code>{reading.device_id}</code></TableCell><TableCell className="reading-value">{reading.value} {reading.unit}</TableCell><TableCell>{reading.quality}</TableCell><TableCell>{new Date(reading.sampled_at_ms).toLocaleTimeString()}</TableCell></TableRow>
                  ))}
                </TableBody>
              </Table>
            )}
          </CardContent>
        </Card>

        <Card className="history-card">
          <CardHeader className="telemetry-card-header">
            <div><p className="eyebrow">History</p><CardTitle>Range</CardTitle></div>
          </CardHeader>
          <CardContent className="telemetry-card-content">
            <div className="range-tabs" role="tablist" aria-label="Historical range">
              {ranges.map((item) => (
                <button key={item} type="button" role="tab" aria-selected={range === item} className={range === item ? "active" : ""} onClick={() => setRange(item)}>{item}</button>
              ))}
            </div>
            <div className="history-placeholder" role="tabpanel" aria-label={`${range} history placeholder`}>
              <span className="history-grid" aria-hidden="true" />
              <div><strong>{range}</strong><p>Historical series not connected</p></div>
            </div>
            <button type="button" className="retry-button telemetry-retry" onClick={reconnect} disabled={reconnecting}>
              {reconnecting ? "Reconnecting…" : "Reconnect preview"}
            </button>
          </CardContent>
        </Card>
      </section>

      <p className="telemetry-disclaimer">Readings come from the local Device-to-NATS-to-Edge-to-PostgreSQL prototype pipeline. No authentication or production credentials are configured.</p>
    </main>
  );
}
