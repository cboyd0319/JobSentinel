// Dev-runtime Web Vitals subscription; metrics stay local and are never sent anywhere.

import { onCLS, onFCP, onINP, onLCP, onTTFB, type Metric } from "web-vitals";

type VitalsCallback = (metric: Metric) => void;

/**
 * Report Web Vitals metrics
 *
 * Core Web Vitals:
 * - LCP (Largest Contentful Paint): Loading performance
 * - INP (Interaction to Next Paint): Interactivity
 * - CLS (Cumulative Layout Shift): Visual stability
 *
 * Other metrics:
 * - FCP (First Contentful Paint): Initial render time
 * - TTFB (Time to First Byte): Server response time
 */
export function reportWebVitals(onReport?: VitalsCallback) {
  const callback = onReport || logMetric;

  onCLS(callback);
  onFCP(callback);
  onINP(callback);
  onLCP(callback);
  onTTFB(callback);
}

/**
 * Default metric handler.
 * Local-first by default: metrics stay in memory unless a caller supplies a
 * local handler. Do not add analytics or network reporting here.
 */
function logMetric(_metric: Metric) {
  // Intentionally no-op.
}
