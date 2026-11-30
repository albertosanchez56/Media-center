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
  cover: string | null;
}

export interface LibraryPage {
  items: LibraryCard[];
  hasMore: boolean;
}

export interface LibraryListRequest {
  library: LibraryId;
  query: string;
  cursor: LibraryCursor | null;
}

export abstract class LibraryTransport {
  abstract list(request: LibraryListRequest): Promise<LibraryPage>;
}
