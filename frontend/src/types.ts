export type HealthStatus = "healthy" | "degraded" | "unreachable";

export interface ServiceSummary {
  name: string;
  version: string;
  status: HealthStatus;
}
