"use client";

import { useEffect, useState } from "react";

import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Badge } from "@/components/ui/badge";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Separator } from "@/components/ui/separator";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";

export type TelemetryView = "ready" | "loading" | "error" | "offline";

const simulatedReadings = [
  { sensor: "Line A pressure", device: "PRESS-101", value: "4.82 bar", trend: "Stable", time: "10:42:18" },
  { sensor: "Bearing temperature", device: "MOTOR-204", value: "58.6 °C", trend: "+0.4 °C", time: "10:42:16" },
  { sensor: "Flow rate", device: "FLOW-033", value: "126.4 L/min", trend: "-1.2 L/min", time: "10:42:12" },
  { sensor: "Tank level", device: "LVL-007", value: "72.1 %", trend: "Stable", time: "10:42:09" },
];

const ranges = ["1 hour", "6 hours", "24 hours", "7 days"];

export default function TelemetryFeature({ view = "ready" }: { view?: TelemetryView }) {
  const [browserOffline, setBrowserOffline] = useState(false);
  const [reconnecting, setReconnecting] = useState(false);
  const [range, setRange] = useState("1 hour");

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
          <span>{reconnecting ? "Reconnecting" : effectiveOffline ? "Browser offline" : "No data transport"}</span>
          <Separator orientation="vertical" className="sync-divider" />
          <Badge variant="outline" className="simulation-badge">Simulated data</Badge>
        </div>
      </header>

      {effectiveOffline && (
        <Alert className="telemetry-alert">
          <AlertTitle>Offline preview</AlertTitle>
          <AlertDescription>Browser connectivity is unavailable. Simulated readings remain visible; no live data is being received.</AlertDescription>
        </Alert>
      )}

      {view === "error" && !effectiveOffline && (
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
        <Card className="telemetry-stat"><CardContent><span>Latest reading</span><strong>{view === "loading" ? "—" : "10:42:18"}</strong><small>{view === "loading" ? "Loading preview" : "Simulated timestamp"}</small></CardContent></Card>
        <Card className="telemetry-stat"><CardContent><span>Sensors in view</span><strong>{view === "loading" ? "—" : "4"}</strong><small>Local preview set</small></CardContent></Card>
        <Card className="telemetry-stat"><CardContent><span>Transport</span><strong>Not configured</strong><small>API/NATS absent</small></CardContent></Card>
      </section>

      <section className="telemetry-grid">
        <Card className="readings-card">
          <CardHeader className="telemetry-card-header">
            <div>
              <p className="eyebrow">Live view</p>
              <CardTitle>Current readings</CardTitle>
            </div>
            <Badge variant="outline" className="telemetry-state-badge">
              {effectiveOffline ? "Offline" : view === "loading" ? "Loading" : view === "error" ? "Error" : "Simulated"}
            </Badge>
          </CardHeader>
          <CardContent className="telemetry-card-content">
            {view === "loading" ? (
              <div className="telemetry-loading" role="status" aria-label="Loading telemetry">
                {[1, 2, 3, 4].map((item) => <div className="skeleton-row" key={item} />)}
              </div>
            ) : (
              <Table>
                <TableHeader>
                  <TableRow><TableHead>Sensor</TableHead><TableHead>Device</TableHead><TableHead>Value</TableHead><TableHead>Trend</TableHead><TableHead>Updated</TableHead></TableRow>
                </TableHeader>
                <TableBody>
                  {simulatedReadings.map((reading) => (
                    <TableRow key={reading.sensor}><TableCell>{reading.sensor}</TableCell><TableCell><code>{reading.device}</code></TableCell><TableCell className="reading-value">{reading.value}</TableCell><TableCell>{reading.trend}</TableCell><TableCell>{reading.time}</TableCell></TableRow>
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

      <p className="telemetry-disclaimer">All readings and timestamps are simulated. No NATS or API transport is active.</p>
    </main>
  );
}
