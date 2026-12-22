import { LibraryId } from '../navigation/navigation';

export const COLLECTION_NAME_LIMIT = 1024;
export const COLLECTION_DESCRIPTION_LIMIT = 4096;

export function collectionNameLength(value: string): number {
  return Array.from(value).length;
}

export type CollectionSort = 'title' | 'year';

export interface Collection {
  id: number;
  name: string;
  description: string | null;
  library: LibraryId;
  cover: string | null;
}

export interface CollectionCursor {
  year: number | null;
  title: string;
  id: number;
}

export interface CollectionCard {
  id: number;
  title: string;
  artist: string;
  album: string;
  year: number | null;
  durationMs: number | null;
  favorite: boolean;
  cover: string | null;
}

export interface CollectionPage {
  items: CollectionCard[];
  hasMore: boolean;
}

export interface CollectionCreateRequest {
  name: string;
  library: LibraryId;
  description: string | null;
}

export interface CollectionUpdateRequest {
  id: number;
  name: string;
  description: string | null;
}

export interface CollectionItemsListRequest {
  collectionId: number;
  sort: CollectionSort;
  cursor: CollectionCursor | null;
}

export interface CollectionItemsAddRequest {
  collectionId: number;
  mediaItemIds: number[];
}

export interface CollectionItemsRemoveRequest {
  collectionId: number;
  mediaItemId: number;
}

export abstract class CollectionTransport {
  abstract list(library: LibraryId): Promise<Collection[]>;
  abstract create(request: CollectionCreateRequest): Promise<Collection>;
  abstract get(id: number): Promise<Collection>;
  abstract update(request: CollectionUpdateRequest): Promise<Collection>;
  abstract remove(id: number): Promise<void>;
  abstract listItems(request: CollectionItemsListRequest): Promise<CollectionPage>;
  abstract addItems(request: CollectionItemsAddRequest): Promise<Collection>;
  abstract removeItem(request: CollectionItemsRemoveRequest): Promise<Collection>;
}
