import { TestBed } from '@angular/core/testing';
import { CollectionItemsCatalog } from './collection-items-catalog';
import {
  Collection,
  CollectionCard,
  CollectionItemsListRequest,
  CollectionPage,
  CollectionTransport,
} from './collection-transport';

function card(id: number, title: string, year: number | null): CollectionCard {
  return {
    id,
    title,
    artist: 'Artista',
    album: '',
    year,
    durationMs: null,
    favorite: false,
    cover: null,
  };
}

class FakeCollections extends CollectionTransport {
  rows: CollectionCard[] = [card(1, 'Alfa', 1999), card(2, 'Beta', null)];
  lastList: CollectionItemsListRequest | null = null;
  listGate: Promise<CollectionPage> | null = null;

  list(): Promise<Collection[]> {
    return Promise.resolve([]);
  }
  create(): Promise<Collection> {
    return Promise.reject('no');
  }
  get(): Promise<Collection> {
    return Promise.reject('no');
  }
  update(): Promise<Collection> {
    return Promise.reject('no');
  }
  remove(): Promise<void> {
    return Promise.resolve();
  }
  listItems(request: CollectionItemsListRequest): Promise<CollectionPage> {
    this.lastList = request;
    return this.listGate ?? Promise.resolve({ items: this.rows, hasMore: false });
  }
  addItems(): Promise<Collection> {
    return Promise.resolve({ id: 4, name: 'Saga', description: null, library: 'movie', cover: null });
  }
  removeItem(): Promise<Collection> {
    this.rows = this.rows.filter((row) => row.id !== 1);
    return Promise.resolve({ id: 4, name: 'Saga', description: null, library: 'movie', cover: null });
  }
}

describe('CollectionItemsCatalog', () => {
  let catalog: CollectionItemsCatalog;
  let transport: FakeCollections;

  beforeEach(() => {
    transport = new FakeCollections();
    TestBed.configureTestingModule({
      providers: [{ provide: CollectionTransport, useValue: transport }],
    });
    catalog = TestBed.inject(CollectionItemsCatalog);
  });

  it('ignores a late list from another collection', async () => {
    let resolveFirst: (page: CollectionPage) => void = () => undefined;
    transport.listGate = new Promise((resolve) => {
      resolveFirst = resolve;
    });
    catalog.show(1, 'title');
    transport.listGate = Promise.resolve({ items: [card(9, 'Noche', 2001)], hasMore: false });
    catalog.show(2, 'title');
    await Promise.resolve();
    resolveFirst({ items: [card(1, 'Alfa', 1999)], hasMore: false });
    await Promise.resolve();
    expect(catalog.items().map((item) => item.id)).toEqual([9]);
  });

  it('asks for the year order when the sort changes', async () => {
    catalog.show(4, 'title');
    await Promise.resolve();
    catalog.show(4, 'year');
    await Promise.resolve();
    expect(transport.lastList).toEqual({ collectionId: 4, sort: 'year', cursor: null });
  });

  it('removes a card from the open collection', async () => {
    catalog.show(4, 'title');
    await Promise.resolve();
    const saved = await catalog.remove(4, 1);
    expect(saved).toBe(true);
    expect(catalog.items().map((item) => item.id)).toEqual([2]);
  });
});
