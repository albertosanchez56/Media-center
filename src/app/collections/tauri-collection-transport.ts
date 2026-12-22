import { Injectable } from '@angular/core';
import { invoke } from '@tauri-apps/api/core';
import { LibraryId } from '../navigation/navigation';
import {
  Collection,
  CollectionCreateRequest,
  CollectionItemsAddRequest,
  CollectionItemsListRequest,
  CollectionItemsRemoveRequest,
  CollectionPage,
  CollectionTransport,
  CollectionUpdateRequest,
} from './collection-transport';

@Injectable({ providedIn: 'root' })
export class TauriCollectionTransport extends CollectionTransport {
  list(library: LibraryId): Promise<Collection[]> {
    return invoke<Collection[]>('collection_list', { request: { library } });
  }

  create(request: CollectionCreateRequest): Promise<Collection> {
    return invoke<Collection>('collection_create', { request });
  }

  get(id: number): Promise<Collection> {
    return invoke<Collection>('collection_get', { request: { id } });
  }

  update(request: CollectionUpdateRequest): Promise<Collection> {
    return invoke<Collection>('collection_update', { request });
  }

  remove(id: number): Promise<void> {
    return invoke<void>('collection_delete', { request: { id } });
  }

  listItems(request: CollectionItemsListRequest): Promise<CollectionPage> {
    return invoke<CollectionPage>('collection_items_list', { request });
  }

  addItems(request: CollectionItemsAddRequest): Promise<Collection> {
    return invoke<Collection>('collection_items_add', { request });
  }

  removeItem(request: CollectionItemsRemoveRequest): Promise<Collection> {
    return invoke<Collection>('collection_items_remove', { request });
  }
}
