"use client";

import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Badge } from "@/components/ui/badge";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Separator } from "@/components/ui/separator";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table";

type Availability = "Available" | "Busy";
type CommandStatus = "Pending" | "Confirmed" | "Indeterminate" | "Failed";

interface Actuator {
  id: string;
  name: string;
  device: string;
  availability: Availability;
  actual: string;
  desired: string;
  command: CommandStatus;
}

const actuators: Actuator[] = [
  { id: "ACT-001", name: "Inlet valve", device: "VALVE-101", availability: "Available", actual: "Closed", desired: "Closed", command: "Confirmed" },
  { id: "ACT-002", name: "Conveyor drive", device: "DRV-204", availability: "Busy", actual: "Running 42%", desired: "Running 60%", command: "Pending" },
  { id: "ACT-003", name: "Cooling fan", device: "FAN-330", availability: "Available", actual: "Stopped", desired: "Running", command: "Indeterminate" },
  { id: "ACT-004", name: "Outlet valve", device: "VALVE-118", availability: "Available", actual: "Open", desired: "Closed", command: "Failed" },
];

function statusClass(status: string) {
  if (status === "Available" || status === "Confirmed") return "state-good";
  if (status === "Busy" || status === "Pending") return "state-warn";
  if (status === "Indeterminate") return "state-indeterminate";
  if (status === "Failed") return "state-failed";
  return "";
}

export default function ActuatorsFeature() {
  return (
    <main className="dashboard-shell actuators-shell">
      <header className="topbar actuators-topbar">
        <div>
          <span className="brand-mark" aria-hidden="true">IIoT</span>
          <div><p className="brand-kicker">Industrial operations</p><h1>Actuators</h1></div>
        </div>
        <Badge variant="outline" className="simulation-badge"><span className="status-dot" />Simulated state only</Badge>
      </header>

      <Alert className="actuator-alert">
        <AlertTitle>Read-only preview</AlertTitle>
        <AlertDescription>Actual, desired, and command state are shown independently. This view sends no hardware commands.</AlertDescription>
      </Alert>

      <section className="actuator-summary" aria-label="Actuator summary">
        <Card className="actuator-stat"><CardContent><span>Registered actuators</span><strong>{actuators.length}</strong><small>Local sample set</small></CardContent></Card>
        <Card className="actuator-stat"><CardContent><span>Available</span><strong>{actuators.filter((item) => item.availability === "Available").length}</strong><small>Not currently busy</small></CardContent></Card>
        <Card className="actuator-stat"><CardContent><span>Active commands</span><strong>{actuators.filter((item) => item.command === "Pending" || item.command === "Indeterminate").length}</strong><small>Awaiting reconciliation</small></CardContent></Card>
      </section>

      <Card className="actuator-card">
        <CardHeader className="actuator-card-header">
          <div><p className="eyebrow">Device projection</p><CardTitle>Actuator state</CardTitle></div>
          <Badge variant="outline" className="actuator-last-update">Last update 10:42:18</Badge>
        </CardHeader>
        <CardContent className="actuator-card-content">
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Actuator</TableHead>
                <TableHead>Availability</TableHead>
                <TableHead>Actual</TableHead>
                <TableHead>Desired</TableHead>
                <TableHead>Command status</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {actuators.map((actuator) => (
                <TableRow key={actuator.id}>
                  <TableCell><div className="actuator-name"><strong>{actuator.name}</strong><code>{actuator.id} · {actuator.device}</code></div></TableCell>
                  <TableCell><Badge variant="outline" className={`state-badge ${statusClass(actuator.availability)}`}><span className="status-dot" />{actuator.availability}</Badge></TableCell>
                  <TableCell><span className="state-value">{actuator.actual}</span></TableCell>
                  <TableCell><span className="state-value desired-value">{actuator.desired}</span></TableCell>
                  <TableCell><Badge variant="outline" className={`state-badge ${statusClass(actuator.command)}`}><span className="status-dot" />{actuator.command}</Badge></TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </CardContent>
      </Card>

      <Separator className="actuator-separator" />
      <section className="state-legend" aria-label="State legend">
        {["Available", "Busy", "Pending", "Confirmed", "Indeterminate", "Failed"].map((state) => (
          <Badge key={state} variant="outline" className={`state-badge ${statusClass(state)}`}><span className="status-dot" />{state}</Badge>
        ))}
      </section>
    </main>
  );
}
