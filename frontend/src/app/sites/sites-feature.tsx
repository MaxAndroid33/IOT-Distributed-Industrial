"use client";

import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Badge } from "@/components/ui/badge";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Separator } from "@/components/ui/separator";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";

export type SitesView = "ready" | "unavailable";

const sites = [
  { name: "Central", role: "Projection and coordination", owner: "Central operations", route: "c-central:443", health: "Healthy", detail: "Synchronized" },
  { name: "Edge A", role: "Site controller", owner: "Plant North", route: "edge-a.internal:8443", health: "Degraded", detail: "Telemetry delay 42 s" },
  { name: "Edge B", role: "Site controller", owner: "Plant South", route: "edge-b.internal:8443", health: "Unavailable", detail: "Route no response" },
];

export default function SitesFeature({ view = "ready" }: { view?: SitesView }) {
  const effectiveUnavailable = view === "unavailable";

  return (
    <main className="dashboard-shell sites-shell">
      <header className="topbar sites-topbar">
        <div>
          <span className="brand-mark" aria-hidden="true">SITE</span>
          <div><p className="brand-kicker">Topology operations</p><h1>Sites</h1></div>
        </div>
        <div className="sync-panel">
          <span className={`live-indicator ${effectiveUnavailable ? "offline" : ""}`} />
          <span>{effectiveUnavailable ? "Preview unavailable" : "Topology ready"}</span>
          <Separator orientation="vertical" className="sync-divider" />
          <Badge variant="outline" className="simulation-badge">Simulated data</Badge>
        </div>
      </header>

      {effectiveUnavailable && (
        <Alert variant="destructive" className="sites-alert">
          <AlertTitle>Edge B unavailable</AlertTitle>
          <AlertDescription>The route for Edge B is unreachable. Central and Edge A remain represented as simulated projections.</AlertDescription>
        </Alert>
      )}

      <section className="sites-summary" aria-label="Sites summary">
        <Card className="sites-stat"><CardContent><span>Registered locations</span><strong>3</strong><small>1 Central, 2 Edge</small></CardContent></Card>
        <Card className="sites-stat"><CardContent><span>Healthy routes</span><strong>1 / 3</strong><small>Central only</small></CardContent></Card>
        <Card className="sites-stat"><CardContent><span>Unavailable routes</span><strong>1</strong><small>Edge B explicit state</small></CardContent></Card>
      </section>

      <Card className="sites-card">
        <CardHeader className="sites-card-header">
          <div><p className="eyebrow">Central and Edge ownership</p><CardTitle>Site topology</CardTitle></div>
          <Badge variant="outline" className="sites-state-badge">Simulated state only</Badge>
        </CardHeader>
        <CardContent className="sites-card-content">
          <Table>
            <TableHeader><TableRow><TableHead>Site</TableHead><TableHead>Role</TableHead><TableHead>Ownership</TableHead><TableHead>Route</TableHead><TableHead>Route health</TableHead></TableRow></TableHeader>
            <TableBody>
              {sites.map((site) => (
                <TableRow key={site.name}>
                  <TableCell><strong className="site-name">{site.name}</strong></TableCell>
                  <TableCell>{site.role}</TableCell>
                  <TableCell>{site.owner}</TableCell>
                  <TableCell><code>{site.route}</code></TableCell>
                  <TableCell>
                    <Badge variant="outline" className={`route-${site.health.toLowerCase()}`}>
                      <span className="status-dot" />{site.health}
                    </Badge>
                    <small className="route-detail">{site.detail}</small>
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </CardContent>
      </Card>

      <p className="sites-disclaimer">All topology, ownership, route health, and timestamps are simulated.</p>
    </main>
  );
}
