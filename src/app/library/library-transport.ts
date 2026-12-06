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

export abstract class LibraryTransport {
  abstract list(request: LibraryListRequest): Promise<LibraryPage>;
  abstract setFavorite(request: FavoriteRequest): Promise<boolean>;
}
