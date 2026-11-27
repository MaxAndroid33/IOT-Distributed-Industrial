import http from 'k6/http';
import { check } from 'k6';
import { Counter, Rate, Trend } from 'k6/metrics';

const ingestUrl = __ENV.INGEST_URL;
const tenantId = __ENV.TENANT_ID || '11111111-1111-1111-1111-111111111111';
const edgeId = __ENV.EDGE_ID || '22222222-2222-2222-2222-222222222222';
const deviceId = __ENV.DEVICE_ID || '33333333-3333-3333-3333-333333333333';

export const options = {
  scenarios: {
    telemetry_5000: {
      executor: 'constant-arrival-rate',
      rate: 5000,
      timeUnit: '1s',
      duration: '30m',
      preAllocatedVUs: 500,
      maxVUs: 1000,
    },
  },
  thresholds: {
    // Thresholds are deliberately not set as passing gates; run reports all raw metrics.
  },
};

const deliveryErrors = new Rate('telemetry_delivery_errors');
const acknowledgements = new Counter('telemetry_acknowledged');
const ingestLatency = new Trend('telemetry_ingest_latency', true);

export function setup() {
  if (!ingestUrl) {
    throw new Error('Set INGEST_URL to the reviewed telemetry ingestion endpoint');
  }
}

export default function () {
  const now = new Date().toISOString();
  const eventId = crypto.randomUUID();
  const payload = JSON.stringify({
    event_id: eventId,
    tenant_id: tenantId,
    edge_id: edgeId,
    device_id: deviceId,
    sensor_id: '44444444-4444-4444-4444-444444444444',
    sampled_at: now,
    observed_at: now,
    sequence: __ITER,
    value: (__VU + __ITER) % 100,
    unit: 'test',
    quality: 'good',
  });

  const response = http.post(ingestUrl, payload, {
    headers: {
      'Content-Type': 'application/json',
      'X-K6-Run-Id': __ENV.RUN_ID || 'unassigned',
    },
    tags: { workload: 'telemetry-5000' },
  });

  ingestLatency.add(response.timings.duration);
  const ok = check(response, {
    'telemetry response is 2xx': (r) => r.status >= 200 && r.status < 300,
  });
  deliveryErrors.add(!ok);
  if (ok) acknowledgements.add(1);
}
