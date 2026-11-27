"use client";

import { useEffect, useState } from "react";

import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Separator } from "@/components/ui/separator";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";

export type OfflineView = "offline" | "reconnecting";

const backlog = [
  { id: "EVT-1048", destination: "Central", state: "Retry", attempts: "3", age: "12 min" },
  { id: "EVT-1047", destination: "Edge A", state: "Poison", attempts: "5", age: "18 min" },
  { id: "EVT-1046", destination: "Central", state: "Conflict", attempts: "1", age: "21 min" },
  { id: "EVT-1045", destination: "Edge B", state: "Retry", attempts: "2", age: "26 min" },
];

export default function OfflineFeature({ view = "offline" }: { view?: OfflineView }) {
  const [browserOffline, setBrowserOffline] = useState(false);
  const [reconnecting, setReconnecting] = useState(view === "reconnecting");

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

  const effectiveReconnecting = reconnecting || view === "reconnecting";
  const effectiveOffline = browserOffline || (view === "offline" && !effectiveReconnecting);

  const reconnect = () => {
    setReconnecting(true);
  };

  return (
    <main className="dashboard-shell offline-shell">
      <header className="topbar offline-topbar">
        <div>
          <span className="brand-mark" aria-hidden="true">OFF</span>
          <div><p className="brand-kicker">Continuity operations</p><h1>Offline autonomy</h1></div>
        </div>
        <div className="sync-panel">
          <span className={`live-indicator ${effectiveOffline ? "offline" : ""}`} />
          <span>{effectiveReconnecting ? "Reconnecting" : effectiveOffline ? "Disconnected" : "Connected"}</span>
          <Separator orientation="vertical" className="sync-divider" />
          <Badge variant="outline" className="simulation-badge">Simulated data</Badge>
        </div>
      </header>

      <Alert className="offline-alert">
        <AlertTitle>{effectiveReconnecting ? "Reconnect reconciliation" : "Local autonomy active"}</AlertTitle>
        <AlertDescription>
          {effectiveReconnecting
            ? "Simulated reconnect started. Replaying the ordered backlog and checking physical confirmations."
            : "Edge control remains available while Central is disconnected. No live transport is active."}
        </AlertDescription>
      </Alert>

      <section className="offline-summary" aria-label="Offline summary">
        <Card className="offline-stat"><CardContent><span>Local control</span><strong>Available</strong><small>Edge A signed policy</small></CardContent></Card>
        <Card className="offline-stat"><CardContent><span>Sync backlog</span><strong>4 events</strong><small>Oldest age 26 min</small></CardContent></Card>
        <Card className="offline-stat"><CardContent><span>Reconciliation</span><strong>{effectiveReconnecting ? "In progress" : "Paused"}</strong><small>Awaiting transport</small></CardContent></Card>
      </section>

      <section className="offline-grid">
        <Card className="autonomy-card">
          <CardHeader className="offline-card-header">
            <div><p className="eyebrow">Device authority</p><CardTitle>Local autonomy</CardTitle></div>
            <Badge variant="outline" className="offline-state-badge">Operating locally</Badge>
          </CardHeader>
          <CardContent className="offline-card-content">
            <div className="autonomy-list">
              <div><span>Telemetry collection</span><strong>Continuous</strong></div>
              <div><span>Actuator commands</span><strong>Authorized locally</strong></div>
              <div><span>Safety feedback</span><strong>Required</strong></div>
              <div><span>Central projection</span><strong>Deferred</strong></div>
            </div>
          </CardContent>
        </Card>

        <Card className="reconcile-card">
          <CardHeader className="offline-card-header">
            <div><p className="eyebrow">Reconnect preview</p><CardTitle>Reconciliation</CardTitle></div>
          </CardHeader>
          <CardContent className="offline-card-content">
            <div className="reconcile-progress" aria-label="Reconciliation status">
              <span className={effectiveReconnecting ? "active" : ""} />
              <span className={effectiveReconnecting ? "active" : ""} />
              <span />
            </div>
            <p>{effectiveReconnecting ? "Resyncing signed events and physical outcomes" : "Reconnect to replay the backlog in sequence"}</p>
            <Button type="button" variant="outline" onClick={reconnect} disabled={effectiveReconnecting}>
              {effectiveReconnecting ? "Reconciling" : "Reconnect and reconcile"}
            </Button>
          </CardContent>
        </Card>
      </section>

      <Card className="backlog-card">
        <CardHeader className="offline-card-header">
          <div><p className="eyebrow">Central and Edge queues</p><CardTitle>Sync backlog</CardTitle></div>
          <Badge variant="outline" className="offline-state-badge">4 queued</Badge>
        </CardHeader>
        <CardContent className="offline-card-content">
          <Table>
            <TableHeader><TableRow><TableHead>Event</TableHead><TableHead>Destination</TableHead><TableHead>State</TableHead><TableHead>Attempts</TableHead><TableHead>Age</TableHead></TableRow></TableHeader>
            <TableBody>
              {backlog.map((item) => (
                <TableRow key={item.id}>
                  <TableCell><code>{item.id}</code></TableCell><TableCell>{item.destination}</TableCell>
                  <TableCell><Badge variant="outline" className={`backlog-${item.state.toLowerCase()}`}>{item.state}</Badge></TableCell>
                  <TableCell>{item.attempts}</TableCell><TableCell>{item.age}</TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </CardContent>
      </Card>

      <p className="offline-disclaimer">All autonomy, backlog, and reconciliation states are simulated. No live command or synchronization transport is active.</p>
    </main>
  );
}
