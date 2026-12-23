export type PipelineStep =
  | "scrape"
  | "download"
  | "decompress"
  | "transcode1080"
  | "transcode360"
  | "packageDash"
  | "verify"
  | "upload"
  | "register"
  | "update";

export type PipelineStepStatus = "idle" | "running" | "success" | "error" | "skipped";

export interface PipelineStepState {
  step: PipelineStep;
  status: PipelineStepStatus;
  message: string | null;
}

export interface PipelineJob {
  id: string;
  reportId: number;
  title: string;
  contentType: string;
  tmdbId: number;
  season: number | null;
  episode: number | null;
  status: "running" | "completed" | "failed" | "cancelled";
  steps: PipelineStepState[];
  logs: string[];
  workdir: string;
}

export interface WorkFileStatus {
  filename: string;
  exists: boolean;
  size: number;
}

export interface StartPipelineInput {
  reportId: number;
  tmdbId: number;
  title: string;
  contentType: string;
  year?: string | null;
  season?: number | null;
  episode?: number | null;
  customTitle?: string | null;
  fromStep?: string | null;
  toStep?: string | null;
  audioTrack?: number | null;
  subtitleTrack?: number | null;
}
