import { browser } from 'k6/browser';
import { check } from 'k6';

const baseUrl = __ENV.BASE_URL;

export const options = {
  scenarios: {
    browser_users_100: {
      executor: 'constant-vus',
      vus: 100,
      duration: '10m',
      gracefulStop: '30s',
      exec: 'browserUser',
    },
  },
};

export function setup() {
  if (!baseUrl) {
    throw new Error('Set BASE_URL to the disposable Next.js dashboard origin');
  }
}

export async function browserUser() {
  const page = await browser.newPage();
  try {
    const response = await page.goto(`${baseUrl}/telemetry`, { waitUntil: 'networkidle' });
    check(response, {
      'telemetry page loaded': (r) => r && r.status() < 400,
    });

    await page.waitForTimeout(1000);
    await page.goto(`${baseUrl}/actuators`, { waitUntil: 'networkidle' });
    await page.waitForTimeout(1000);
  } finally {
    await page.close();
  }
}
