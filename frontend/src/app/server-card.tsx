"use client";

import { Alert, AlertDescription } from "@/components/ui/alert";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";

interface ServerSnapshot {
  health: { role: string; status: string };
  readiness: { role: string; ready: boolean };
}

interface ServerCardProps {
  name: "Central" | "Edge" | "Device";
  url: string;
  snapshot?: ServerSnapshot;
  isLoading: boolean;
  isFetching: boolean;
  isError: boolean;
  browserOffline: boolean;
  onRetry: () => void;
}

export default function ServerCard({ name, url, snapshot, isLoading, isFetching, isError, browserOffline, onRetry }: ServerCardProps) {
  const disconnected = browserOffline || isError;
  const state = isLoading ? "Checking" : disconnected ? "Disconnected" : snapshot?.readiness.ready ? "Ready" : "Not ready";

  return (
    <Card className="server-card" aria-busy={isLoading || isFetching}>
      <CardHeader className="card-heading p-0">
        <div><span className="eyebrow">Server role</span><CardTitle>{name}</CardTitle></div>
        <Badge variant="outline" className={`status-badge ${disconnected ? "status-error" : snapshot?.readiness.ready ? "status-ready" : "status-checking"}`}><span className="status-dot" />{state}</Badge>
      </CardHeader>

      <CardContent className="p-0">
        <dl className="metrics">
          <div><dt>Health</dt><dd>{snapshot?.health.status ?? (isLoading ? "Checking…" : "Unavailable")}</dd></div>
          <div><dt>Readiness</dt><dd>{snapshot ? (snapshot.readiness.ready ? "Ready" : "Not ready") : isLoading ? "Checking…" : "Unavailable"}</dd></div>
        </dl>
        <div className="endpoint-row"><span className="endpoint-label">Public URL</span><code title={url}>{url}</code></div>
        {(isError || browserOffline) && (
          <Alert variant="destructive" className="mt-4 border-0 bg-transparent p-0">
            <AlertDescription>
              <Button variant="outline" size="sm" className="retry-button" onClick={onRetry} disabled={browserOffline || isFetching}>{isFetching ? "Retrying…" : "Retry connection"}</Button>
            </AlertDescription>
          </Alert>
        )}
      </CardContent>
    </Card>
  );
}
