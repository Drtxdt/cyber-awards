export type HonorCategory =
  | "messaging"
  | "browser"
  | "electron"
  | "developer"
  | "game"
  | "cache"
  | "large";

export type EverythingStatus = {
  available: boolean;
  message?: string | null;
};

export type HonorItem = {
  id: string;
  name: string;
  category: HonorCategory;
  count: number;
  pathsSample: string[];
  sizeBytes?: number | null;
  jokes: string[];
};

export type HonorTotals = {
  electronApps: number;
  browsers: number;
  messagingApps: number;
  developerTools: number;
  nodeVersions: number;
  pythonEnvironments: number;
  electronEvidenceFiles: number;
  electronPortableCandidates: number;
  electronDriveCount: number;
  electronColonizationIndex: number;
  fullStackScore: number;
};

export type SpotlightMetric = {
  id: string;
  title: string;
  value: string;
  subtitle: string;
  joke: string;
};

export type HonorReport = {
  generatedAt: string;
  categories: Partial<Record<HonorCategory, HonorItem[]>>;
  totals: HonorTotals;
  topLargeItems: HonorItem[];
  spotlightMetrics: SpotlightMetric[];
  finalAward: string;
  easterEgg?: string | null;
};

export type RawDebugItem = {
  path: string;
  sizeBytes?: number | null;
  matchedCategory?: HonorCategory | null;
  matchedRuleId?: string | null;
  matchedRuleName?: string | null;
};

export type DebugLargeCandidate = {
  path: string;
  sizeBytes?: number | null;
};

export type DebugReport = {
  schemaVersion: number;
  generatedAt: string;
  report: HonorReport;
  rawLargeCandidates: RawDebugItem[];
  unknownLargeCandidates: DebugLargeCandidate[];
  notes: string[];
};
