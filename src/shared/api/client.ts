//! Typed wrappers over the Tauri commands. Every miteve-api call goes through
//! the Rust core; this module is the only place the webview names commands.

import { invoke } from "@tauri-apps/api/core";

import type { PipelineJob, StartPipelineInput, WorkFileStatus } from "./pipeline";
import type {
  AppConfig,
  Container,
  Content,
  ContentRequest,
  FullProfile,
  Genre,
  InsertEpisodesResponse,
  PageResponse,
  SeasonRequest,
  SessionInfo,
  SuggestedContentReport,
  TmdbDetails,
  UploadResponse,
} from "./types";

export const commands = {
  // Config
  getConfig: () => invoke<AppConfig>("get_config"),
  setConfig: (config: AppConfig) => invoke<AppConfig>("set_config", { next: config }),

  // Session
  login: (email: string, password: string) =>
    invoke<SessionInfo>("login", { email, password }),
  logout: () => invoke<void>("logout"),
  getSession: () => invoke<SessionInfo | null>("get_session"),

  // Suggestions
  getSuggestions: (page: number, size: number) =>
    invoke<PageResponse<SuggestedContentReport>>("get_suggestions", { page, size }),
  getRejectedSuggestions: (page: number, size: number) =>
    invoke<PageResponse<SuggestedContentReport>>("get_rejected_suggestions", { page, size }),
  getSuggestion: (id: number) =>
    invoke<SuggestedContentReport>("get_suggestion", { id }),
  suggestionExists: (tmdbId: number, contentTypeId: number) =>
    invoke<boolean>("suggestion_exists", { tmdbId, contentTypeId }),
  updateSuggestionStatus: (id: number, statusId: number, rejectionReason?: string | null) =>
    invoke<void>("update_suggestion_status", { id, statusId, rejectionReason }),

  // Contents
  getContentByTmdb: (tmdbId: number) =>
    invoke<Content | null>("get_content_by_tmdb", { tmdbId }),
  getContent: (id: string) => invoke<Content>("get_content", { id }),
  searchContents: (title: string, page: number, size: number) =>
    invoke<PageResponse<Content>>("search_contents", { title, page, size }),
  likeContent: (title: string) => invoke<Content | null>("like_content", { title }),
  getContainers: () => invoke<Container[]>("get_containers"),
  getGenres: () => invoke<Genre[]>("get_genres"),
  getProfileMain: (userId: string) =>
    invoke<FullProfile>("get_profile_main", { userId }),
  createContent: (request: ContentRequest) =>
    invoke<Content>("create_content", { request }),
  updateContent: (id: string, request: ContentRequest) =>
    invoke<Content>("update_content", { id, request }),
  addSeasons: (contentId: string, request: SeasonRequest) =>
    invoke<InsertEpisodesResponse>("add_seasons", { contentId, request }),

  // Upload
  uploadToServer: (filename: string) =>
    invoke<UploadResponse>("upload_to_server", { filename }),
  verifyDash: (slug: string, contentType: string, tmdbId: number) =>
    invoke<string>("verify_dash", { slug, contentType, tmdbId }),

  // TMDB
  getTmdbDetails: (tmdbId: number, contentType: string) =>
    invoke<TmdbDetails>("get_tmdb_details", { tmdbId, contentType }),

  // Text
  slugify: (text: string) => invoke<string>("slugify", { text }),

  // Local pipeline
  startPipeline: (input: StartPipelineInput) =>
    invoke<string>("start_pipeline", { input }),
  getJob: (jobId: string) => invoke<PipelineJob | null>("get_job", { jobId }),
  listJobs: () => invoke<PipelineJob[]>("list_jobs"),
  cancelJob: (jobId: string) => invoke<boolean>("cancel_job", { jobId }),
  checkWorkFiles: (
    reportId: number,
    season: number | null,
    episode: number | null,
    filenames: string[],
  ) => invoke<WorkFileStatus[]>("check_work_files", { reportId, season, episode, filenames }),
  checkRemotePath: (remoteRel: string, isDir: boolean) =>
    invoke<boolean>("check_remote_path", { remoteRel, isDir }),
};
