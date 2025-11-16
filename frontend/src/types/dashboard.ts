export interface TimeSeriesData {
  timestamp: string;
  value: number;
}

export interface Stat {
  value: number;
  subtext: string;
}

export interface DashboardStats {
  totalEvents: Stat;
  activeAlerts: Stat;
  openCases: Stat;
  resolvedCases: Stat;
}

export interface DashboardMetrics {
  eventVolume: TimeSeriesData[];
  alertTrends: TimeSeriesData[];

  stats: DashboardStats;
}
