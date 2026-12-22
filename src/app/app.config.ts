import { ApplicationConfig, provideBrowserGlobalErrorListeners } from '@angular/core';
import { FileDialog } from './import/file-dialog';
import { ImportTransport } from './import/import-transport';
import { TauriFileDialog } from './import/tauri-file-dialog';
import { TauriImportTransport } from './import/tauri-import-transport';
import { LibraryTransport } from './library/library-transport';
import { TauriLibraryTransport } from './library/tauri-library-transport';
import { PlaylistTransport } from './playlists/playlist-transport';
import { TauriPlaylistTransport } from './playlists/tauri-playlist-transport';
import { CollectionTransport } from './collections/collection-transport';
import { TauriCollectionTransport } from './collections/tauri-collection-transport';

export const appConfig: ApplicationConfig = {
  providers: [
    provideBrowserGlobalErrorListeners(),
    { provide: FileDialog, useExisting: TauriFileDialog },
    { provide: ImportTransport, useExisting: TauriImportTransport },
    { provide: LibraryTransport, useExisting: TauriLibraryTransport },
    { provide: PlaylistTransport, useExisting: TauriPlaylistTransport },
    { provide: CollectionTransport, useExisting: TauriCollectionTransport },
  ],
};
