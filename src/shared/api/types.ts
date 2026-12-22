//! TypeScript mirrors of the Rust wire models (`src-tauri/src/services/models.rs`)
//! and of the session info returned by the auth commands.

export interface PageResponse<T> {
  content: T[];
  totalPages: number;
  totalElements: number;
  number: number;
}

export interface SuggestedContentReport {
  id: number;
  message: string;
  reportedAt: string;
  userId: number;
  userEmail: string;
  statusId: number;
  statusName: string;
  tmdbId: number;
  contentTypeName: string;
  rejectionReason: string | null;
}

export interface UpdateSuggestedContentReportStatus {
  statusId: number;
  rejectionReason?: string | null;
}

export interface ContentRequest {
  tmdbId: number;
  title: string;
  year: number;
  tagline: string | null;
  description: string;
  rating: number;
  age: number;
  cover: string;
  background: string;
  trailer: string;
  trailerDuration: number;
  endTime: number | null;
  comingSoon: boolean;
  note: string | null;
  typeId: number;
  genresList: number[];
  containerId: number;
  containerPosition: number;
}

export interface Genre {
  id: number;
  name: string;
}

export interface MiniContainer {
  id: number;
  name: string;
}

export interface ContainerElement {
  id: number;
  position: number;
}

export interface Container {
  id: number;
  name: string;
  elementsList: ContainerElement[];
}

export interface SeasonLite {
  id: string | null;
  seasonNumber: number | null;
}

export interface Content {
  id: string;
  tmdbId: number;
  title: string;
  year: number;
  tagline: string | null;
  description: string;
  rating: number;
  age: number;
  cover: string;
  background: string;
  trailer: string;
  trailerDuration: number;
  endTime: number | null;
  comingSoon: boolean;
  note: string | null;
  type: string;
  container: MiniContainer | null;
  position: number | null;
  genresList: Genre[];
  seasonsList: SeasonLite[];
}

export interface EpisodeRequest {
  episodeNumber: number;
  title: string;
  description: string;
  cover: string;
}

export interface SeasonRequest {
  seasonNumber: number;
  comingSoon: boolean;
  episodesList: EpisodeRequest[];
}

export interface InsertEpisodesResponse {
  id: string;
  seasonsList: SeasonLite[];
}

export interface FullProfile {
  id: number;
  name: string;
}

export interface UploadResponse {
  success: boolean;
  message: string;
  filename: string;
  localPath: string;
  remotePath: string;
  commandOutput: string;
}

export interface SessionInfo {
  userId: string;
  authorities: string[];
  expiresAt: number;
}

export interface TmdbDetails {
  title: string;
  posterUrl: string | null;
  backdropUrl: string | null;
  year: string | null;
  rating: number;
  overview: string;
  tagline: string | null;
  genres: string[];
}

export interface AppConfig {
  apiBaseUrl: string | null;
  tmdbApiKey: string | null;
  sshHost: string | null;
  sshPort: number | null;
  sshUser: string | null;
  remoteRoot: string | null;
  sshPassword: string | null;
}
