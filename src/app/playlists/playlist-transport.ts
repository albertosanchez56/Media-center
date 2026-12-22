import { LibraryId } from '../navigation/navigation';

export const PLAYLIST_NAME_LIMIT = 1024;

/** Cuenta códigos Unicode, igual que `chars()` en Rust. */
export function playlistNameLength(value: string): number {
  return Array.from(value).length;
}

export interface Playlist {
  id: number;
  name: string;
  /** Nula si la fila no tiene una biblioteca de esta versión. */
  library: LibraryId | null;
}

export interface PlaylistCreateRequest {
  name: string;
  library: LibraryId;
}

export interface PlaylistRenameRequest {
  id: number;
  name: string;
}

export abstract class PlaylistTransport {
  abstract list(): Promise<Playlist[]>;
  abstract create(request: PlaylistCreateRequest): Promise<Playlist>;
  abstract rename(request: PlaylistRenameRequest): Promise<Playlist>;
  abstract remove(id: number): Promise<void>;
}
