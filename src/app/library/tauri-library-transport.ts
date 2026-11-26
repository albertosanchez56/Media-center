import { Injectable } from '@angular/core';
import { invoke } from '@tauri-apps/api/core';
import { LibraryListRequest, LibraryPage, LibraryTransport } from './library-transport';

@Injectable({ providedIn: 'root' })
export class TauriLibraryTransport extends LibraryTransport {
  list(request: LibraryListRequest): Promise<LibraryPage> {
    return invoke<LibraryPage>('library_list', { request });
  }
}
