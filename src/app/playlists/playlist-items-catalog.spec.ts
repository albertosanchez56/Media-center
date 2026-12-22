import { TestBed } from '@angular/core/testing';
import { PlaylistItemsCatalog } from './playlist-items-catalog';
import {
  Playlist,
  PlaylistAppearance,
  PlaylistItemsAddRequest,
  PlaylistItemsRemoveRequest,
  PlaylistItemsReorderRequest,
  PlaylistTransport,
} from './playlist-transport';

function appearance(id: number, mediaItemId: number, title: string): PlaylistAppearance {
  return {
    id,
    mediaItemId,
    position: id,
    title,
    artist: 'Artista',
    album: '',
    durationMs: null,
    cover: null,
  };
}

class FakePlaylists extends PlaylistTransport {
  rows: PlaylistAppearance[] = [appearance(1, 10, 'Canción A'), appearance(2, 10, 'Canción A')];
  listGate: Promise<PlaylistAppearance[]> | null = null;
  reorderFailure: string | null = null;
  lastReorder: PlaylistItemsReorderRequest | null = null;

  list(): Promise<Playlist[]> {
    return Promise.resolve([]);
  }
  create(): Promise<Playlist> {
    return Promise.reject('no');
  }
  rename(): Promise<Playlist> {
    return Promise.reject('no');
  }
  remove(): Promise<void> {
    return Promise.resolve();
  }
  listItems(): Promise<PlaylistAppearance[]> {
    return this.listGate ?? Promise.resolve(this.rows);
  }
  addItems(request: PlaylistItemsAddRequest): Promise<PlaylistAppearance[]> {
    return Promise.resolve(this.rows);
  }
  removeItem(request: PlaylistItemsRemoveRequest): Promise<PlaylistAppearance[]> {
    this.rows = this.rows.filter((row) => row.id !== request.appearanceId);
    return Promise.resolve(this.rows);
  }
  reorderItems(request: PlaylistItemsReorderRequest): Promise<PlaylistAppearance[]> {
    this.lastReorder = request;
    if (this.reorderFailure !== null) {
      return Promise.reject(this.reorderFailure);
    }
    this.rows = request.appearanceIds.map(
      (id, position) => this.rows.find((row) => row.id === id) ?? appearance(id, 0, String(position)),
    );
    return Promise.resolve(this.rows);
  }
}

describe('PlaylistItemsCatalog', () => {
  let catalog: PlaylistItemsCatalog;
  let transport: FakePlaylists;

  beforeEach(() => {
    transport = new FakePlaylists();
    TestBed.configureTestingModule({
      providers: [{ provide: PlaylistTransport, useValue: transport }],
    });
    catalog = TestBed.inject(PlaylistItemsCatalog);
  });

  it('ignores a late list from another playlist', async () => {
    let resolveFirst: (rows: PlaylistAppearance[]) => void = () => undefined;
    transport.listGate = new Promise((resolve) => {
      resolveFirst = resolve;
    });
    catalog.show(1);
    transport.listGate = Promise.resolve([appearance(9, 3, 'Noche')]);
    catalog.show(2);
    await Promise.resolve();
    resolveFirst([appearance(1, 10, 'Canción A')]);
    await Promise.resolve();
    expect(catalog.items().map((item) => item.id)).toEqual([9]);
  });

  it('sends the previous appearance ids when reordering', async () => {
    catalog.show(4);
    await Promise.resolve();
    const saved = await catalog.reorder(4, [2, 1]);
    expect(saved).toBe(true);
    expect(transport.lastReorder).toEqual({
      playlistId: 4,
      previousIds: [1, 2],
      appearanceIds: [2, 1],
    });
    expect(catalog.items().map((item) => item.id)).toEqual([2, 1]);
  });

  it('keeps the confirmed order when reorder fails', async () => {
    catalog.show(4);
    await Promise.resolve();
    transport.reorderFailure = 'No se ha podido guardar la playlist.';
    const saved = await catalog.reorder(4, [2, 1]);
    expect(saved).toBe(false);
    expect(catalog.items().map((item) => item.id)).toEqual([1, 2]);
    expect(catalog.error()).toBe('No se ha podido guardar la playlist.');
  });

  it('adds to a playlist that is not open and clears the pending write', async () => {
    catalog.show(4);
    await Promise.resolve();
    const saved = await catalog.add(8, [10]);
    expect(saved).toBe(true);
    expect(catalog.busy()).toBe(false);
    expect(catalog.items().map((item) => item.id)).toEqual([1, 2]);
  });

  it('ignores a late write after opening another playlist', async () => {
    let resolveAdd: (rows: PlaylistAppearance[]) => void = () => undefined;
    transport.addItems = () =>
      new Promise((resolve) => {
        resolveAdd = resolve;
      });
    catalog.show(4);
    await Promise.resolve();
    const pending = catalog.add(4, [10]);
    catalog.show(9);
    await Promise.resolve();
    resolveAdd([appearance(3, 10, 'Nueva')]);
    expect(await pending).toBe(false);
    expect(catalog.items().map((item) => item.id)).toEqual([1, 2]);
  });
});
