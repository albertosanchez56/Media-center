import { Injectable } from '@angular/core';
import { invoke } from '@tauri-apps/api/core';
import {
  CoverChangeRequest,
  CoverUpdateResult,
  DetailRequest,
  FavoriteRequest,
  ItemUpdateRequest,
  ItemUpdateResult,
  LibraryDetail,
  LibraryListRequest,
  LibraryPage,
  LibraryTransport,
  SetCoverRequest,
} from './library-transport';

@Injectable({ providedIn: 'root' })
export class TauriLibraryTransport extends LibraryTransport {
  list(request: LibraryListRequest): Promise<LibraryPage> {
    return invoke<LibraryPage>('library_list', { request });
  }

  setFavorite(request: FavoriteRequest): Promise<boolean> {
    return invoke<boolean>('library_set_favorite', { request });
  }

  getItem(request: DetailRequest): Promise<LibraryDetail> {
    return invoke<LibraryDetail>('library_get_item', { request });
  }

  updateItem(request: ItemUpdateRequest): Promise<ItemUpdateResult> {
    return invoke<ItemUpdateResult>('library_update_item', { request });
  }

  setCover(request: SetCoverRequest): Promise<CoverUpdateResult> {
    return invoke<CoverUpdateResult>('library_set_cover', { request });
  }

  restoreCover(request: CoverChangeRequest): Promise<CoverUpdateResult> {
    return invoke<CoverUpdateResult>('library_restore_cover', { request });
  }
}
