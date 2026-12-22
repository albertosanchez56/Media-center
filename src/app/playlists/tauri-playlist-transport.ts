import { Injectable } from '@angular/core';
import { invoke } from '@tauri-apps/api/core';
import {
  Playlist,
  PlaylistCreateRequest,
  PlaylistRenameRequest,
  PlaylistTransport,
} from './playlist-transport';

@Injectable({ providedIn: 'root' })
export class TauriPlaylistTransport extends PlaylistTransport {
  list(): Promise<Playlist[]> {
    return invoke<Playlist[]>('playlist_list');
  }

  create(request: PlaylistCreateRequest): Promise<Playlist> {
    return invoke<Playlist>('playlist_create', { request });
  }

  rename(request: PlaylistRenameRequest): Promise<Playlist> {
    return invoke<Playlist>('playlist_rename', { request });
  }

  remove(id: number): Promise<void> {
    return invoke<void>('playlist_delete', { request: { id } });
  }
}
