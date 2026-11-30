import { TestBed } from '@angular/core/testing';
import { LibraryCatalog } from './library-catalog';
import { LibraryCard, LibraryListRequest, LibraryPage, LibraryTransport } from './library-transport';

class FakeLibrary extends LibraryTransport {
  calls: LibraryListRequest[] = [];
  pending: Promise<LibraryPage> | null = null;

  list(request: LibraryListRequest): Promise<LibraryPage> {
    this.calls.push({
      library: request.library,
      query: request.query,
      cursor: request.cursor === null ? null : { ...request.cursor },
    });
    return this.pending ?? Promise.resolve(pageFor(request));
  }
}

function card(id: number, title: string): LibraryCard {
  return { id, title, artist: '', album: '', durationMs: null, cover: null };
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
      { library: 'music', query: '', cursor: { title: '', id: 1 } },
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
});
