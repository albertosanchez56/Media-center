import { TestBed } from '@angular/core/testing';
import { CollectionCatalog } from './collection-catalog';
import { Collection, CollectionTransport } from './collection-transport';

class FakeCollections extends CollectionTransport {
  rows: Collection[] = [];
  listGate: Promise<Collection[]> | null = null;

  list(): Promise<Collection[]> {
    return this.listGate ?? Promise.resolve(this.rows);
  }

  create(): Promise<Collection> {
    const created = { id: 8, name: 'Nueva', description: null, library: 'video' as const, cover: null };
    this.rows = [...this.rows, created];
    return Promise.resolve(created);
  }

  get(): Promise<Collection> {
    return Promise.reject('no');
  }

  update(): Promise<Collection> {
    return Promise.resolve({ id: 1, name: 'Renombrada', description: null, library: 'music', cover: null });
  }

  remove(): Promise<void> {
    return Promise.resolve();
  }

  listItems(): Promise<{ items: []; hasMore: false }> {
    return Promise.resolve({ items: [], hasMore: false });
  }

  addItems(): Promise<Collection> {
    return Promise.reject('no');
  }

  removeItem(): Promise<Collection> {
    return Promise.reject('no');
  }
}

describe('CollectionCatalog', () => {
  let catalog: CollectionCatalog;
  let transport: FakeCollections;

  beforeEach(() => {
    transport = new FakeCollections();
    TestBed.configureTestingModule({
      providers: [{ provide: CollectionTransport, useValue: transport }],
    });
    catalog = TestBed.inject(CollectionCatalog);
  });

  it('ignores a late list from another library', async () => {
    let release: (rows: Collection[]) => void = () => undefined;
    transport.listGate = new Promise((resolve) => {
      release = resolve;
    });
    catalog.show('music');
    transport.listGate = Promise.resolve([
      { id: 2, name: 'Sala', description: null, library: 'movie', cover: null },
    ]);
    catalog.show('movie');
    await Promise.resolve();
    release([{ id: 1, name: 'Viaje', description: null, library: 'music', cover: null }]);
    await Promise.resolve();
    expect(catalog.collections().map((collection) => collection.id)).toEqual([2]);
  });

  it('does not restore a deleted collection when an older list arrives', async () => {
    transport.rows = [{ id: 1, name: 'Viaje', description: null, library: 'music', cover: null }];
    catalog.show('music');
    await Promise.resolve();
    let release: (rows: Collection[]) => void = () => undefined;
    transport.listGate = new Promise((resolve) => {
      release = resolve;
    });
    catalog.show('music');
    await catalog.remove(1);
    release([{ id: 1, name: 'Viaje', description: null, library: 'music', cover: null }]);
    await Promise.resolve();
    expect(catalog.collections()).toEqual([]);
  });
});
