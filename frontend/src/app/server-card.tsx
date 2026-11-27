"use client";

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

export default function ServerCard({
  name,
  url,
  snapshot,
  isLoading,
  isFetching,
  isError,
  browserOffline,
  onRetry,
}: ServerCardProps) {
  const disconnected = browserOffline || isError;
  const state = isLoading
    ? "Checking"
    : disconnected
      ? "Disconnected"
      : snapshot?.readiness.ready
        ? "Ready"
        : "Not ready";

  return (
    <article className="server-card" aria-busy={isLoading || isFetching}>
      <div className="card-heading">
        <div>
          <span className="eyebrow">Server role</span>
          <h2>{name}</h2>
        </div>
        <span className={`status-badge ${disconnected ? "status-error" : snapshot?.readiness.ready ? "status-ready" : "status-checking"}`}>
          <span className="status-dot" />
          {state}
        </span>
      </div>

      <dl className="metrics">
        <div>
          <dt>Health</dt>
          <dd>{snapshot?.health.status ?? (isLoading ? "Checking…" : "Unavailable")}</dd>
        </div>
        <div>
          <dt>Readiness</dt>
          <dd>{snapshot ? (snapshot.readiness.ready ? "Ready" : "Not ready") : isLoading ? "Checking…" : "Unavailable"}</dd>
        </div>
      </dl>

      <div className="endpoint-row">
        <span className="endpoint-label">Public URL</span>
        <code title={url}>{url}</code>
      </div>

      {(isError || browserOffline) && (
        <button className="retry-button" type="button" onClick={onRetry} disabled={browserOffline || isFetching}>
          {isFetching ? "Retrying…" : "Retry connection"}
        </button>
      )}
    </article>
  );
}
