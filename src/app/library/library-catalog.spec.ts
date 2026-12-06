import { TestBed } from '@angular/core/testing';
import { LibraryCatalog } from './library-catalog';
import {
  DetailRequest,
  FavoriteRequest,
  LibraryCard,
  LibraryDetail,
  LibraryListRequest,
  LibraryPage,
  LibraryTransport,
} from './library-transport';

class FakeLibrary extends LibraryTransport {
  calls: LibraryListRequest[] = [];
  favoriteCalls: FavoriteRequest[] = [];
  pending: Promise<LibraryPage> | null = null;
  favoritePending: Promise<boolean> | null = null;
  favoriteFailure: string | null = null;

  list(request: LibraryListRequest): Promise<LibraryPage> {
    this.calls.push({
      library: request.library,
      query: request.query,
      favoritesOnly: request.favoritesOnly,
      cursor: request.cursor === null ? null : { ...request.cursor },
    });
    return this.pending ?? Promise.resolve(pageFor(request));
  }

  setFavorite(request: FavoriteRequest): Promise<boolean> {
    this.favoriteCalls.push({ ...request });
    if (this.favoriteFailure !== null) {
      return Promise.reject(this.favoriteFailure);
    }
    return this.favoritePending ?? Promise.resolve(request.favorite);
  }

  getItem(_request: DetailRequest): Promise<LibraryDetail> {
    return Promise.reject('La ficha no está en esta biblioteca.');
  }

  updateItem(): Promise<never> {
    return Promise.reject('No se han podido guardar los cambios.');
  }

  setCover(): Promise<never> {
    return Promise.reject('No se ha podido guardar la portada.');
  }

  restoreCover(): Promise<never> {
    return Promise.reject('No se ha podido guardar la portada.');
  }
}

function card(id: number, title: string, favorite = false): LibraryCard {
  return { id, title, artist: '', album: '', durationMs: null, favorite, cover: null };
}

function pageFor(request: LibraryListRequest): LibraryPage {
  if (request.library === 'video') {
    return { items: [card(9, 'Video')], hasMore: false };
  }
  if (request.cursor === null) {
    return { items: [card(1, '')], hasMore: true };
  }
  return { items: [card(2, 'Cancion')], hasMore: false };
}

describe('LibraryCatalog', () => {
  let transport: FakeLibrary;
  let catalog: LibraryCatalog;

  beforeEach(() => {
    transport = new FakeLibrary();
    TestBed.configureTestingModule({
      providers: [{ provide: LibraryTransport, useValue: transport }],
    });
    catalog = TestBed.inject(LibraryCatalog);
  });

  it('asks for the next page with the last title and does not repeat it while it is in flight', async () => {
    catalog.show('music', 0);
    await Promise.resolve();
    expect(transport.calls[0].cursor).toBeNull();
    expect(catalog.cards().map((item) => item.id)).toEqual([1]);

    let release: (page: LibraryPage) => void = () => undefined;
    transport.pending = new Promise((resolve) => {
      release = resolve;
    });
    catalog.continue();
    catalog.continue();
    expect(transport.calls.filter((call) => call.cursor !== null)).toEqual([
      { library: 'music', query: '', favoritesOnly: false, cursor: { title: '', id: 1 } },
    ]);
    release({ items: [card(2, 'Cancion')], hasMore: false });
    await transport.pending;
    await Promise.resolve();
    expect(catalog.cards().map((item) => item.id)).toEqual([1, 2]);
  });

  it('discards a response that belongs to the previous library', async () => {
    let release: (page: LibraryPage) => void = () => undefined;
    transport.pending = new Promise((resolve) => {
      release = resolve;
    });
    catalog.show('music', 0);
    transport.pending = null;
    catalog.show('video', 0);
    await Promise.resolve();
    expect(catalog.cards()).toEqual([card(9, 'Video')]);
    release({ items: [card(8, 'Tardía')], hasMore: false });
    await Promise.resolve();
    expect(catalog.cards()).toEqual([card(9, 'Video')]);
  });

  it('clears the visible cards and drops the previous query response', async () => {
    catalog.show('music', 0);
    await Promise.resolve();
    expect(catalog.cards().map((item) => item.id)).toEqual([1]);

    let release: (page: LibraryPage) => void = () => undefined;
    transport.pending = new Promise((resolve) => {
      release = resolve;
    });
    catalog.show('music', 0, '  Sol  ');
    expect(catalog.cards()).toEqual([]);
    expect(catalog.updating()).toBe(true);
    expect(catalog.hasQuery()).toBe(true);
    expect(transport.calls.at(-1)?.query).toBe('Sol');
    catalog.show('music', 0, 'Sol');
    expect(transport.calls.filter((call) => call.query === 'Sol').length).toBe(1);

    transport.pending = null;
    catalog.show('music', 1, 'Sol');
    await Promise.resolve();
    release({ items: [card(8, 'Tardía')], hasMore: false });
    await Promise.resolve();
    expect(catalog.cards().map((item) => item.id)).toEqual([1]);
    expect(catalog.updating()).toBe(false);
  });

  it('treats a blank query as the full library', async () => {
    catalog.show('music', 0, '   ');
    await Promise.resolve();
    expect(transport.calls[0].query).toBe('');
    expect(catalog.hasQuery()).toBe(false);
    expect(catalog.updating()).toBe(false);
  });

  it('ignores a second write on the same card and keeps the confirmed value', async () => {
    catalog.show('music', 0);
    await Promise.resolve();
    let release: (value: boolean) => void = () => undefined;
    transport.favoritePending = new Promise((resolve) => {
      release = resolve;
    });
    catalog.setFavorite(1, true);
    catalog.setFavorite(1, false);
    expect(transport.favoriteCalls).toEqual([{ id: 1, library: 'music', favorite: true }]);
    expect(catalog.pendingFavorites().has(1)).toBe(true);
    expect(catalog.cards()[0].favorite).toBe(true);
    release(true);
    await transport.favoritePending;
    await Promise.resolve();
    expect(catalog.cards()[0].favorite).toBe(true);
    expect(catalog.pendingFavorites().size).toBe(0);
  });

  it('restores the card when saving fails and leaves the other cards usable', async () => {
    transport.pending = Promise.resolve({
      items: [card(1, 'Una'), card(2, 'Otra', true)],
      hasMore: false,
    });
    catalog.show('music', 0);
    await Promise.resolve();
    transport.favoriteFailure = 'SQLITE_BUSY';
    catalog.setFavorite(1, true);
    await Promise.resolve();
    expect(catalog.cards().map((item) => item.favorite)).toEqual([false, true]);
    expect(catalog.favoriteError()).toBe('No se ha podido guardar el favorito.');
    expect(catalog.pendingFavorites().size).toBe(0);
    catalog.setFavorite(2, false);
    await Promise.resolve();
    expect(transport.favoriteCalls.map((call) => call.id)).toEqual([1, 2]);
  });

  it('reloads the filtered pages after a confirmed change and ignores the old page', async () => {
    catalog.show('music', 0, 'Sol', true);
    await Promise.resolve();
    expect(transport.calls[0]).toEqual({
      library: 'music',
      query: 'Sol',
      favoritesOnly: true,
      cursor: null,
    });
    let releaseList: (page: LibraryPage) => void = () => undefined;
    transport.pending = new Promise((resolve) => {
      releaseList = resolve;
    });
    catalog.continue();
    let releaseFavorite: (value: boolean) => void = () => undefined;
    transport.favoritePending = new Promise((resolve) => {
      releaseFavorite = resolve;
    });
    catalog.setFavorite(1, true);
    const callsBefore = transport.calls.length;
    transport.pending = Promise.resolve({ items: [card(4, 'Queda', true)], hasMore: false });
    releaseFavorite(true);
    await transport.favoritePending;
    await Promise.resolve();
    await Promise.resolve();
    expect(transport.calls.length).toBe(callsBefore + 1);
    expect(transport.calls.at(-1)).toEqual({
      library: 'music',
      query: 'Sol',
      favoritesOnly: true,
      cursor: null,
    });
    expect(catalog.cards().map((item) => item.id)).toEqual([4]);
    releaseList({ items: [card(8, 'Tardía', true)], hasMore: false });
    await Promise.resolve();
    expect(catalog.cards().map((item) => item.id)).toEqual([4]);
  });

  it('drops a favorite response after the library changes', async () => {
    catalog.show('music', 0);
    await Promise.resolve();
    let release: (value: boolean) => void = () => undefined;
    transport.favoritePending = new Promise((resolve) => {
      release = resolve;
    });
    catalog.setFavorite(1, true);
    transport.favoritePending = null;
    transport.pending = null;
    catalog.show('video', 0);
    await Promise.resolve();
    release(true);
    await Promise.resolve();
    expect(catalog.cards()).toEqual([card(9, 'Video')]);
    expect(catalog.favoriteError()).toBeNull();
  });
});
