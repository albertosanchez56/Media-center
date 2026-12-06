import { LibraryId } from '../navigation/navigation';

export interface LibraryCursor {
  title: string;
  id: number;
}

export interface LibraryCard {
  id: number;
  title: string;
  artist: string;
  album: string;
  durationMs: number | null;
  favorite: boolean;
  cover: string | null;
}

export interface LibraryPage {
  items: LibraryCard[];
  hasMore: boolean;
}

export interface LibraryListRequest {
  library: LibraryId;
  query: string;
  favoritesOnly: boolean;
  cursor: LibraryCursor | null;
}

export interface FavoriteRequest {
  id: number;
  library: LibraryId;
  favorite: boolean;
}

/** Estado ya guardado del archivo principal. No es una comprobación del disco. */
export type FileRecordStatus = 'available' | 'missing' | 'unknown';

export interface LibraryDetail {
  id: number;
  title: string;
  artist: string;
  album: string;
  genre: string;
  year: number | null;
  description: string;
  durationMs: number | null;
  favorite: boolean;
  cover: string | null;
  fileStatus: FileRecordStatus;
}

export interface DetailRequest {
  id: number;
  library: LibraryId;
}

export abstract class LibraryTransport {
  abstract list(request: LibraryListRequest): Promise<LibraryPage>;
  abstract setFavorite(request: FavoriteRequest): Promise<boolean>;
  abstract getItem(request: DetailRequest): Promise<LibraryDetail>;
}
