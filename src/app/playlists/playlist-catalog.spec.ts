import { TestBed } from '@angular/core/testing';
import { PlaylistCatalog } from './playlist-catalog';
import { Playlist, PlaylistTransport } from './playlist-transport';

class FakePlaylists extends PlaylistTransport {
  rows: Playlist[] = [];
  listGate: Promise<Playlist[]> | null = null;

  list(): Promise<Playlist[]> {
    return this.listGate ?? Promise.resolve(this.rows);
  }

  create(): Promise<Playlist> {
    const created = { id: 8, name: 'Nueva', library: 'video' as const };
    this.rows = [...this.rows, created];
    return Promise.resolve(created);
  }

  rename(): Promise<Playlist> {
    return Promise.resolve({ id: 1, name: 'Renombrada', library: 'music' });
  }

  remove(): Promise<void> {
    return Promise.resolve();
  }
  listItems(): Promise<[]> {
    return Promise.resolve([]);
  }
  addItems(): Promise<[]> {
    return Promise.resolve([]);
  }
  removeItem(): Promise<[]> {
    return Promise.resolve([]);
  }
  reorderItems(): Promise<[]> {
    return Promise.resolve([]);
  }
}

describe('PlaylistCatalog', () => {
  let catalog: PlaylistCatalog;
  let transport: FakePlaylists;

  beforeEach(() => {
    transport = new FakePlaylists();
    TestBed.configureTestingModule({
      providers: [{ provide: PlaylistTransport, useValue: transport }],
    });
    catalog = TestBed.inject(PlaylistCatalog);
  });

  it('ignores a late list after a playlist is created', async () => {
    let release: (rows: Playlist[]) => void = () => undefined;
    transport.listGate = new Promise((resolve) => {
      release = resolve;
    });
    catalog.load();
    await catalog.create('Nueva', 'video');
    release([]);
    await Promise.resolve();
    expect(catalog.playlists().map((playlist) => playlist.id)).toEqual([8]);
  });

  it('does not restore a deleted playlist when an older list arrives', async () => {
    transport.rows = [{ id: 1, name: 'Viaje', library: 'music' }];
    catalog.load();
    await Promise.resolve();
    let release: (rows: Playlist[]) => void = () => undefined;
    transport.listGate = new Promise((resolve) => {
      release = resolve;
    });
    catalog.load();
    await catalog.remove(1);
    release([{ id: 1, name: 'Viaje', library: 'music' }]);
    await Promise.resolve();
    expect(catalog.playlists()).toEqual([]);
  });
});
