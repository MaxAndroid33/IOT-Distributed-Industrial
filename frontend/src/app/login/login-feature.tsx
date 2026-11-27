"use client";

import { useState } from "react";
import type { FormEvent } from "react";

import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";

export default function LoginFeature() {
  const [operatorId, setOperatorId] = useState("");
  const [passcode, setPasscode] = useState("");
  const [errors, setErrors] = useState<{ operatorId?: string; passcode?: string }>({});
  const [status, setStatus] = useState<"idle" | "loading" | "error" | "success">("idle");

  function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const nextErrors: { operatorId?: string; passcode?: string } = {};
    if (!operatorId.trim()) nextErrors.operatorId = "Enter an operator ID.";
    if (!passcode) nextErrors.passcode = "Enter a passcode.";
    setErrors(nextErrors);

    if (Object.keys(nextErrors).length > 0) {
      setStatus("idle");
      return;
    }

    setStatus("loading");
    window.setTimeout(() => {
      setStatus(passcode.trim().toLowerCase() === "denied" ? "error" : "success");
    }, 650);
  }

  return (
    <main className="login-shell">
      <section className="login-panel" aria-labelledby="login-title">
        <div className="login-brand">
          <span className="brand-mark" aria-hidden="true">IIoT</span>
          <div><p className="brand-kicker">Industrial operations</p><h1 id="login-title">Local access preview</h1></div>
        </div>

        <Card className="login-card">
          <CardHeader className="login-card-header">
            <div>
              <CardTitle>Sign in</CardTitle>
              <p>Interface foundation only</p>
            </div>
            <Badge variant="outline" className="simulation-badge">Simulated</Badge>
          </CardHeader>
          <CardContent>
            {status === "error" && (
              <Alert variant="destructive" className="login-alert">
                <AlertTitle>Simulated access denied</AlertTitle>
                <AlertDescription>No request was sent and no credentials were stored.</AlertDescription>
              </Alert>
            )}
            {status === "success" && (
              <Alert className="login-alert login-success">
                <AlertTitle>Simulated sign-in accepted</AlertTitle>
                <AlertDescription>This preview does not establish a session or authorization grant.</AlertDescription>
              </Alert>
            )}

            <form className="login-form" onSubmit={handleSubmit} noValidate>
              <div className="form-field">
                <Label htmlFor="operator-id">Operator ID</Label>
                <Input
                  id="operator-id"
                  name="operatorId"
                  autoComplete="off"
                  value={operatorId}
                  onChange={(event) => setOperatorId(event.target.value)}
                  placeholder="operator-01"
                  aria-invalid={Boolean(errors.operatorId)}
                  aria-describedby={errors.operatorId ? "operator-id-error" : undefined}
                  disabled={status === "loading"}
                />
                {errors.operatorId && <span id="operator-id-error" className="field-error">{errors.operatorId}</span>}
              </div>

              <div className="form-field">
                <Label htmlFor="passcode">Passcode</Label>
                <Input
                  id="passcode"
                  name="passcode"
                  type="password"
                  autoComplete="off"
                  value={passcode}
                  onChange={(event) => setPasscode(event.target.value)}
                  placeholder="Demo passcode"
                  aria-invalid={Boolean(errors.passcode)}
                  aria-describedby={errors.passcode ? "passcode-error" : "passcode-note"}
                  disabled={status === "loading"}
                />
                {errors.passcode ? <span id="passcode-error" className="field-error">{errors.passcode}</span> : <span id="passcode-note" className="field-note">Use any value except denied to preview success.</span>}
              </div>

              {status === "loading" && <div className="login-loading" role="status"><span aria-hidden="true" />Checking simulated sign-in…</div>}

              <Button type="submit" className="login-submit" disabled={status === "loading"}>
                {status === "loading" ? "Checking…" : "Preview sign-in"}
              </Button>
            </form>
          </CardContent>
        </Card>
        <p className="login-disclaimer">No credentials are transmitted or persisted.</p>
      </section>
    </main>
  );
}
