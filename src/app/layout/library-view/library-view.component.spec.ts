import { TestBed } from '@angular/core/testing';
import { FileDialog } from '../../import/file-dialog';
import { ImportTransport } from '../../import/import-transport';
import { ImportSession } from '../../import/import-session';
import {
  CoverChangeRequest,
  CoverUpdateResult,
  DetailRequest,
  FavoriteRequest,
  FileRecordStatus,
  ItemUpdateRequest,
  ItemUpdateResult,
  LibraryCard,
  LibraryDetail,
  LibraryListRequest,
  LibraryPage,
  LibraryTransport,
  SetCoverRequest,
} from '../../library/library-transport';
import { LIBRARIES } from '../../navigation/navigation';
import { NavigationService } from '../../navigation/navigation.service';
import { PlaylistCatalog } from '../../playlists/playlist-catalog';
import { Playlist, PlaylistTransport } from '../../playlists/playlist-transport';
import {
  Collection,
  CollectionCard,
  CollectionItemsListRequest,
  CollectionTransport,
} from '../../collections/collection-transport';
import { LibraryViewComponent } from './library-view.component';

class FakeDialog extends FileDialog {
  filesResult: string | string[] | null = null;

  openFiles(): Promise<string | string[] | null> {
    return Promise.resolve(this.filesResult);
  }

  openFolder(): Promise<string | string[] | null> {
    return Promise.resolve(null);
  }

  openFile(): Promise<string | string[] | null> {
    return Promise.resolve(null);
  }

  image: string | null = 'C:\\portada.png';

  openImage(): Promise<string | null> {
    return Promise.resolve(this.image);
  }
}

class FakeLibrary extends LibraryTransport {
  calls: LibraryListRequest[] = [];
  page: LibraryPage = { items: [], hasMore: false };
  failure: string | null = null;
  handler: ((request: LibraryListRequest) => Promise<LibraryPage>) | null = null;

  favoriteCalls: FavoriteRequest[] = [];
  favoriteHandler: ((request: FavoriteRequest) => Promise<boolean>) | null = null;

  list(request: LibraryListRequest): Promise<LibraryPage> {
    this.calls.push({
      library: request.library,
      query: request.query,
      favoritesOnly: request.favoritesOnly,
      cursor: request.cursor === null ? null : { ...request.cursor },
    });
    if (this.handler !== null) {
      return this.handler(request);
    }
    if (this.failure !== null) {
      return Promise.reject(this.failure);
    }
    return Promise.resolve(this.page);
  }

  setFavorite(request: FavoriteRequest): Promise<boolean> {
    this.favoriteCalls.push({ ...request });
    if (this.favoriteHandler !== null) {
      return this.favoriteHandler(request);
    }
    return Promise.resolve(request.favorite);
  }

  detailCalls: DetailRequest[] = [];
  detailHandler: ((request: DetailRequest) => Promise<LibraryDetail>) | null = null;

  getItem(request: DetailRequest): Promise<LibraryDetail> {
    this.detailCalls.push({ ...request });
    if (this.detailHandler !== null) {
      return this.detailHandler(request);
    }
    return Promise.resolve(detailOf(request.id, 'available'));
  }

  updateCalls: ItemUpdateRequest[] = [];
  updateHandler: ((request: ItemUpdateRequest) => Promise<ItemUpdateResult>) | null = null;

  updateItem(request: ItemUpdateRequest): Promise<ItemUpdateResult> {
    this.updateCalls.push({ ...request });
    if (this.updateHandler !== null) {
      return this.updateHandler(request);
    }
    return Promise.resolve({
      kind: 'saved',
      detail: {
        ...detailOf(request.id, 'available', request.title),
        artist: request.artist,
        album: request.album,
        genre: request.genre,
        year: request.year,
        description: request.description,
      },
    });
  }

  coverResult: CoverUpdateResult | null = null;

  setCover(request: SetCoverRequest): Promise<CoverUpdateResult> {
    return Promise.resolve(
      this.coverResult ?? {
        kind: 'saved',
        detail: {
          ...detailOf(request.id, 'available'),
          cover: 'user/nueva.png',
          selectedCoverSource: 'user',
          hasEmbeddedCover: true,
        },
      },
    );
  }

  restoreCover(request: CoverChangeRequest): Promise<CoverUpdateResult> {
    return Promise.resolve(
      this.coverResult ?? {
        kind: 'saved',
        detail: {
          ...detailOf(request.id, 'available'),
          cover: 'embedded/11.jpg',
          selectedCoverSource: 'embedded',
          hasEmbeddedCover: true,
        },
      },
    );
  }
}

function detailOf(id: number, fileStatus: FileRecordStatus, title = 'Cancion'): LibraryDetail {
  return {
    id,
    title,
    artist: 'Artista',
    album: 'Disco',
    genre: `Genero ${id}`,
    year: 1999,
    description: `Notas ${id}`,
    durationMs: 1000,
    favorite: false,
    cover: id === 12 ? null : 'embedded/11.jpg',
    selectedCoverSource: id === 12 ? null : 'embedded',
    hasEmbeddedCover: id !== 12,
    fileStatus,
    imported: {
      title,
      artist: 'Artista',
      album: 'Disco',
      genre: `Genero ${id}`,
      year: 1999,
    },
  };
}

function card(id: number, libraryTitle: string, cover: string | null, favorite = false): LibraryCard {
  return {
    id,
    title: libraryTitle,
    artist: 'Artista',
    album: 'Disco',
    durationMs: 1000,
    favorite,
    cover,
  };
}

describe('LibraryViewComponent', () => {
  const dialog = new FakeDialog();
  let library: FakeLibrary;
  const added: { playlistId: number; mediaItemIds: number[] }[] = [];
  const addedToCollection: { collectionId: number; mediaItemIds: number[] }[] = [];
  const collections: Collection[] = [{ id: 4, name: 'Saga', description: null, library: 'music', cover: null }];
  const collectionCards: CollectionCard[] = [
    {
      id: 1,
      title: 'Canción A',
      artist: 'Artista',
      album: 'Disco',
      year: 1999,
      durationMs: 1000,
      favorite: true,
      cover: null,
    },
  ];
  const collectionLists: CollectionItemsListRequest[] = [];

  beforeEach(async () => {
    library = new FakeLibrary();
    added.length = 0;
    addedToCollection.length = 0;
    collectionLists.length = 0;
    collectionCards.splice(0, collectionCards.length, {
      id: 1,
      title: 'Canción A',
      artist: 'Artista',
      album: 'Disco',
      year: 1999,
      durationMs: 1000,
      favorite: true,
      cover: null,
    });
    await TestBed.configureTestingModule({
      imports: [LibraryViewComponent],
      providers: [
        { provide: FileDialog, useValue: dialog },
        { provide: LibraryTransport, useValue: library },
        {
          provide: PlaylistTransport,
          useValue: {
            list: () => Promise.resolve([{ id: 7, name: 'Viaje', library: 'music' } satisfies Playlist]),
            create: () => Promise.reject('no'),
            rename: () => Promise.reject('no'),
            remove: () => Promise.resolve(),
            listItems: () => Promise.resolve([]),
            addItems: (request: { playlistId: number; mediaItemIds: number[] }) => {
              added.push(request);
              return Promise.resolve([]);
            },
            removeItem: () => Promise.resolve([]),
            reorderItems: () => Promise.resolve([]),
          },
        },
        {
          provide: CollectionTransport,
          useValue: {
            list: (libraryId: string) => Promise.resolve(collections.filter((entry) => entry.library === libraryId)),
            create: () => Promise.reject('no'),
            get: (id: number) => Promise.resolve(collections.find((entry) => entry.id === id)!),
            update: () => Promise.reject('no'),
            remove: () => Promise.resolve(),
            listItems: (request: CollectionItemsListRequest) => {
              collectionLists.push(request);
              return Promise.resolve({ items: [...collectionCards], hasMore: false });
            },
            addItems: (request: { collectionId: number; mediaItemIds: number[] }) => {
              addedToCollection.push(request);
              return Promise.resolve(collections[0]);
            },
            removeItem: (request: { collectionId: number; mediaItemId: number }) => {
              const index = collectionCards.findIndex((card) => card.id === request.mediaItemId);
              if (index >= 0) {
                collectionCards.splice(index, 1);
              }
              return Promise.resolve(collections[0]);
            },
          },
        },
        {
          provide: ImportTransport,
          useValue: {
            folderStatus: () => Promise.resolve({ path: 'C:\\Biblioteca', state: 'proposed' }),
            start: () => Promise.resolve(),
            cancel: () => Promise.resolve(),
            listen: () => Promise.resolve(() => undefined),
            addCard: () => Promise.resolve({ itemId: 1, library: 'music', title: '', message: '' }),
          },
        },
      ],
    }).compileComponents();
  });

  it('should show the title, empty state and import button without a panel', async () => {
    const fixture = TestBed.createComponent(LibraryViewComponent);
    const movies = LIBRARIES.find((library) => library.id === 'movie')!;
    fixture.componentRef.setInput('library', movies);
    await fixture.whenStable();

    const element = fixture.nativeElement as HTMLElement;
    expect(element.querySelector('h1')?.textContent).toContain('Películas');
    expect(element.querySelector('.library-content')?.textContent).toContain(movies.emptyTitle);
    expect(element.querySelector('.import-button')?.textContent).toContain('Importar');
    expect(element.querySelector('.import-panel')).toBeNull();
  });

  it('should keep a long mp4 path readable and the chosen library after changing section', async () => {
    const fixture = TestBed.createComponent(LibraryViewComponent);
    const music = LIBRARIES.find((library) => library.id === 'music')!;
    const videos = LIBRARIES.find((library) => library.id === 'video')!;
    const long = `C:\\${'carpeta larga\\'.repeat(8)}clip.mp4`;
    dialog.filesResult = long;
    fixture.componentRef.setInput('library', music);
    await fixture.whenStable();

    const element = fixture.nativeElement as HTMLElement;
    element.querySelector<HTMLButtonElement>('.import-button')!.click();
    await fixture.whenStable();
    const chooseFiles = [...element.querySelectorAll('button')].find((button) =>
      button.textContent?.includes('Elegir archivos'),
    );
    chooseFiles!.click();
    await fixture.whenStable();

    expect(element.querySelector('.path-name')?.textContent).toBe('clip.mp4');
    expect(element.querySelector('.path-full')?.getAttribute('title')).toBe(long);
    expect(element.querySelector('.summary')?.textContent).toContain('Música');

    element.querySelector<HTMLInputElement>('input[value="movie"]')!.dispatchEvent(new Event('change'));
    await fixture.whenStable();
    expect(element.querySelector('.summary')?.textContent).toContain('Películas');

    fixture.componentRef.setInput('library', videos);
    await fixture.whenStable();
    expect(element.querySelector('h1')?.textContent).toContain('Vídeos');
    expect(element.querySelector('.summary')?.textContent).toContain('Películas');
    expect(element.querySelector('.summary')?.textContent).toContain('clip.mp4');
  });

  it('shows only the active library and keeps each card id', async () => {
    library.page = {
      hasMore: false,
      items: [card(11, 'Cancion', 'embedded/11.jpg'), card(12, '', 'embedded/nota.tiff')],
    };
    const fixture = TestBed.createComponent(LibraryViewComponent);
    const music = LIBRARIES.find((entry) => entry.id === 'music')!;
    fixture.componentRef.setInput('library', music);
    await fixture.whenStable();

    const element = fixture.nativeElement as HTMLElement;
    const articles = [...element.querySelectorAll('article')];
    expect(articles.map((article) => article.getAttribute('data-item-id'))).toEqual(['11', '12']);
    expect(element.textContent).toContain('Cancion');
    expect(element.textContent).toContain('Sin título');
    expect(element.textContent).toContain('Artista');
    expect(element.textContent).toContain('0:01');
    expect(element.querySelector('img')?.getAttribute('src')).toBe('http://cover.localhost/embedded/11.jpg');
    expect(articles[1].querySelector('img')).toBeNull();
    expect(library.calls[0].cursor).toBeNull();
    expect(library.calls[0].library).toBe('music');
    expect(element.querySelector('[role="alert"]')).toBeNull();
  });

  it('keeps the list when one cover fails and switches view without another query', async () => {
    library.page = { hasMore: false, items: [card(4, 'Cancion', 'embedded/4.jpg')] };
    const fixture = TestBed.createComponent(LibraryViewComponent);
    fixture.componentRef.setInput('library', LIBRARIES[0]);
    await fixture.whenStable();
    const element = fixture.nativeElement as HTMLElement;
    const before = library.calls.length;
    element.querySelector('img')!.dispatchEvent(new Event('error'));
    await fixture.whenStable();
    expect(element.querySelector('img')).toBeNull();
    expect(element.querySelector('article app-icon')).not.toBeNull();
    expect(element.querySelector('[role="alert"]')).toBeNull();
    expect(element.textContent).toContain('Cancion');

    [...element.querySelectorAll('button')].find((button) => button.textContent?.includes('Lista'))!.click();
    await fixture.whenStable();
    expect(element.querySelector('.cards')?.getAttribute('data-view')).toBe('list');
    expect(element.querySelector('.album')?.textContent).toContain('Disco');
    expect(library.calls.length).toBe(before);
  });

  it('reloads after an import and discards a response from the previous library', async () => {
    const pending: { release: (page: LibraryPage) => void } = {
      release: () => undefined,
    };
    library.handler = (request) => {
      if (request.library === 'music') {
        return new Promise((resolve) => {
          pending.release = resolve;
        });
      }
      return Promise.resolve({ hasMore: false, items: [card(9, 'Video', null)] });
    };
    const fixture = TestBed.createComponent(LibraryViewComponent);
    fixture.componentRef.setInput('library', LIBRARIES[0]);
    fixture.detectChanges();
    expect(fixture.nativeElement.textContent).toContain('Cargando la biblioteca');
    expect(fixture.nativeElement.textContent).not.toContain('Todavía no hay');

    fixture.componentRef.setInput('library', LIBRARIES[1]);
    fixture.detectChanges();
    await Promise.resolve();
    fixture.detectChanges();
    pending.release({ hasMore: false, items: [card(3, 'Musica tardía', null)] });
    await Promise.resolve();
    fixture.detectChanges();
    const element = fixture.nativeElement as HTMLElement;
    expect(element.textContent).toContain('Video');
    expect(element.textContent).not.toContain('Musica tardía');
    expect(element.querySelector('article')?.getAttribute('data-item-id')).toBe('9');

    const calls = library.calls.length;
    library.handler = () => Promise.resolve({ hasMore: false, items: [card(9, 'Video', null)] });
    TestBed.inject(ImportSession).libraryRevision.update((value) => value + 1);
    fixture.detectChanges();
    await fixture.whenStable();
    expect(library.calls.length).toBeGreaterThan(calls);
    expect(library.calls.at(-1)?.library).toBe('video');
  });

  it('shows an error instead of the empty library and retries the same page', async () => {
    library.failure = 'No se ha podido leer la biblioteca.';
    const fixture = TestBed.createComponent(LibraryViewComponent);
    fixture.componentRef.setInput('library', LIBRARIES[2]);
    await fixture.whenStable();
    const element = fixture.nativeElement as HTMLElement;
    expect(element.querySelector('[role="alert"]')?.textContent).toContain('No se ha podido leer');
    expect(element.textContent).not.toContain('Todavía no hay');
    library.failure = null;
    library.page = { hasMore: false, items: [card(1, 'Pelicula', null)] };
    [...element.querySelectorAll('button')].find((button) => button.textContent?.includes('Reintentar'))!.click();
    await fixture.whenStable();
    expect(element.textContent).toContain('Pelicula');
    expect(library.calls.at(-1)?.cursor).toBeNull();
  });

  it('searches once after a pause, hides the old cards and restores the list', async () => {
    library.page = { hasMore: false, items: [card(1, 'Cancion', null)] };
    const fixture = TestBed.createComponent(LibraryViewComponent);
    fixture.componentRef.setInput('library', LIBRARIES[0]);
    await fixture.whenStable();
    expect(library.calls).toEqual([
      expect.objectContaining({ library: 'music', query: '', cursor: null }),
    ]);

    let release: (page: LibraryPage) => void = () => undefined;
    library.handler = () =>
      new Promise((resolve) => {
        release = resolve;
      });
    const input = fixture.nativeElement.querySelector('input[type="search"]') as HTMLInputElement;
    input.value = 'Ca';
    input.dispatchEvent(new Event('input'));
    input.value = 'Cancion';
    input.dispatchEvent(new Event('input'));
    await new Promise((resolve) => setTimeout(resolve, 250));
    fixture.detectChanges();
    expect(library.calls.length).toBe(1);

    await new Promise((resolve) => setTimeout(resolve, 80));
    fixture.detectChanges();
    expect(library.calls.at(-1)?.query).toBe('Cancion');
    expect(fixture.nativeElement.textContent).toContain('Actualizando los resultados');
    expect(fixture.nativeElement.textContent).not.toContain('Artista');

    release({ hasMore: false, items: [] });
    await Promise.resolve();
    fixture.detectChanges();
    expect(fixture.nativeElement.textContent).toContain('Ninguna ficha coincide');
    expect(fixture.nativeElement.textContent).not.toContain('Importa canciones');

    const beforeView = library.calls.length;
    const viewButton = [...(fixture.nativeElement as HTMLElement).querySelectorAll('button')].find((button) =>
      button.textContent?.includes('Lista'),
    );
    (viewButton as HTMLButtonElement).click();
    await fixture.whenStable();
    expect(fixture.nativeElement.querySelector('.cards, .library-content')).not.toBeNull();
    expect(library.calls.length).toBe(beforeView);

    library.handler = () => Promise.resolve({ hasMore: false, items: [card(1, 'Cancion', null)] });
    input.value = '   ';
    input.dispatchEvent(new Event('input'));
    await new Promise((resolve) => setTimeout(resolve, 320));
    await Promise.resolve();
    fixture.detectChanges();
    expect(library.calls.at(-1)?.query).toBe('');
    expect(fixture.nativeElement.textContent).toContain('Cancion');
    expect(fixture.nativeElement.textContent).not.toContain('Ninguna ficha coincide');
  });

  it('drops a search response when the library changes', async () => {
    let release: (page: LibraryPage) => void = () => undefined;
    library.handler = (request) => {
      if (request.library === 'music' && request.query === 'Cancion') {
        return new Promise((resolve) => {
          release = resolve;
        });
      }
      return Promise.resolve({ hasMore: false, items: [card(9, 'Video', null)] });
    };
    const fixture = TestBed.createComponent(LibraryViewComponent);
    fixture.componentRef.setInput('library', LIBRARIES[0]);
    await fixture.whenStable();

    const input = fixture.nativeElement.querySelector('input[type="search"]') as HTMLInputElement;
    input.value = 'Cancion';
    input.dispatchEvent(new Event('input'));
    await new Promise((resolve) => setTimeout(resolve, 320));
    fixture.detectChanges();
    expect(fixture.nativeElement.textContent).toContain('Actualizando los resultados');

    fixture.componentRef.setInput('library', LIBRARIES[1]);
    await fixture.whenStable();
    release({ hasMore: false, items: [card(3, 'Cancion tardía', null)] });
    await fixture.whenStable();

    const element = fixture.nativeElement as HTMLElement;
    expect(element.querySelector<HTMLInputElement>('input[type="search"]')?.value).toBe('');
    expect(element.textContent).toContain('Video');
    expect(element.textContent).not.toContain('Cancion tardía');
    expect(element.querySelector('article')?.getAttribute('data-item-id')).toBe('9');
  });

  it('filters favorites in both views and restores a card when saving fails', async () => {
    library.page = { hasMore: false, items: [card(1, 'Cancion', null, true)] };
    const fixture = TestBed.createComponent(LibraryViewComponent);
    fixture.componentRef.setInput('library', LIBRARIES[0]);
    await fixture.whenStable();

    const element = fixture.nativeElement as HTMLElement;
    const favorites = [...element.querySelectorAll('button')].find((button) =>
      button.textContent?.includes('Favoritos'),
    ) as HTMLButtonElement;
    library.page = { hasMore: false, items: [] };
    favorites.click();
    await fixture.whenStable();
    expect(library.calls.at(-1)?.favoritesOnly).toBe(true);
    expect(element.textContent).toContain('Ningún favorito en esta biblioteca');
    expect(element.textContent).not.toContain('Importa canciones');

    library.page = { hasMore: false, items: [card(1, 'Cancion', null, true)] };
    favorites.click();
    await fixture.whenStable();
    const listButton = [...element.querySelectorAll('button')].find((button) => button.textContent?.includes('Lista'));
    (listButton as HTMLButtonElement).click();
    fixture.detectChanges();
    const mark = element.querySelector('button.favorite') as HTMLButtonElement;
    expect(mark.getAttribute('aria-label')).toBe('Quitar de favoritos');

    let release: () => void = () => undefined;
    library.favoriteHandler = () =>
      new Promise((_resolve, reject) => {
        release = () => reject('ocupada');
      });
    mark.click();
    mark.click();
    fixture.detectChanges();
    expect(library.favoriteCalls).toEqual([{ id: 1, library: 'music', favorite: false }]);
    expect(mark.disabled).toBe(true);
    release();
    await Promise.resolve();
    fixture.detectChanges();
    expect(element.textContent).toContain('No se ha podido guardar el favorito.');
    expect(mark.getAttribute('aria-pressed')).toBe('true');
    expect(mark.disabled).toBe(false);

    favorites.click();
    library.page = { hasMore: false, items: [card(9, 'Video', null)] };
    fixture.componentRef.setInput('library', LIBRARIES[1]);
    await fixture.whenStable();
    const moved = [...element.querySelectorAll('button')].find((button) =>
      button.textContent?.includes('Favoritos'),
    ) as HTMLButtonElement;
    expect(moved.getAttribute('aria-pressed')).toBe('false');
    expect(library.calls.at(-1)?.favoritesOnly).toBe(false);
    expect(library.calls.at(-1)?.library).toBe('video');
  });

  it('opens a card from the grid and the list without using the favorite button', async () => {
    library.page = { hasMore: false, items: [card(11, 'Cancion', 'embedded/11.jpg', true)] };
    const fixture = TestBed.createComponent(LibraryViewComponent);
    fixture.componentRef.setInput('library', LIBRARIES[0]);
    await fixture.whenStable();
    const element = fixture.nativeElement as HTMLElement;
    const queries = library.calls.length;

    element.querySelector<HTMLButtonElement>('button.favorite')!.click();
    await fixture.whenStable();
    expect(element.querySelector('.detail')).toBeNull();

    element.querySelector<HTMLButtonElement>('button.open-card')!.click();
    await fixture.whenStable();
    expect(element.querySelector('.detail')?.textContent).toContain('Genero 11');
    expect(element.querySelector('.detail')?.textContent).toContain('Disponible según el registro');
    expect(element.querySelector('.detail img')?.getAttribute('src')).toBe('http://cover.localhost/embedded/11.jpg');
    expect(library.calls.length).toBe(queries);

    element.querySelector<HTMLButtonElement>('.detail-back')!.click();
    await fixture.whenStable();
    expect(element.querySelector('.detail')).toBeNull();
    expect(document.activeElement).toBe(element.querySelector('button.open-card'));
    expect(library.calls.length).toBe(queries);

    [...element.querySelectorAll('button')].find((button) => button.textContent?.includes('Lista'))!.click();
    fixture.detectChanges();
    element.querySelector<HTMLButtonElement>('button.open-card')!.click();
    await fixture.whenStable();
    expect(element.querySelector('.cards')?.getAttribute('data-view')).toBe('list');
    expect(element.querySelector('.detail')).not.toBeNull();
  });

  it('keeps the library scroll and ignores a late detail from another card or library', async () => {
    library.page = {
      hasMore: false,
      items: [card(1, 'Cancion', null), card(2, 'Otra', null)],
    };
    const pending = new Map<number, (detail: LibraryDetail) => void>();
    library.detailHandler = (request) =>
      new Promise((resolve) => {
        pending.set(request.id, resolve);
      });
    const fixture = TestBed.createComponent(LibraryViewComponent);
    fixture.componentRef.setInput('library', LIBRARIES[0]);
    await fixture.whenStable();
    const element = fixture.nativeElement as HTMLElement;
    const parent = element.parentElement as HTMLElement;
    parent.style.overflowY = 'scroll';
    parent.style.height = '80px';
    element.style.minHeight = '400px';
    parent.scrollTop = 30;

    element.querySelector<HTMLButtonElement>('button.open-card')!.click();
    fixture.detectChanges();
    expect(element.textContent).toContain('Cargando la ficha');
    element.querySelector<HTMLButtonElement>('.detail-back')!.click();
    fixture.detectChanges();
    element.querySelectorAll<HTMLButtonElement>('button.open-card')[1].click();
    fixture.detectChanges();
    pending.get(2)!(detailOf(2, 'missing', 'Otra'));
    await fixture.whenStable();
    pending.get(1)!(detailOf(1, 'available', 'Cancion'));
    await fixture.whenStable();
    expect(element.querySelector('.file-status')?.textContent).toContain('Marcado como no disponible');
    expect(element.querySelector('.detail')?.textContent).toContain('Genero 2');
    expect(element.querySelector('.detail')?.textContent).not.toContain('Genero 1');
    element.querySelector<HTMLButtonElement>('.detail-back')!.click();
    await fixture.whenStable();

    element.querySelector<HTMLButtonElement>('button.open-card')!.click();
    fixture.detectChanges();
    fixture.componentRef.setInput('library', LIBRARIES[1]);
    await fixture.whenStable();
    pending.get(1)!(detailOf(1, 'available', 'Cancion'));
    await fixture.whenStable();
    expect(element.querySelector('.detail')).toBeNull();
    expect(element.querySelector('h1')?.textContent).toContain('Vídeos');
    expect(element.textContent).not.toContain('Genero 1');

    fixture.componentRef.setInput('library', LIBRARIES[0]);
    await fixture.whenStable();
    parent.scrollTop = 30;
    element.querySelector<HTMLButtonElement>('button.open-card')!.click();
    fixture.detectChanges();
    element.querySelector<HTMLButtonElement>('.detail-back')!.click();
    await fixture.whenStable();
    expect(parent.scrollTop).toBe(30);
    expect(element.querySelector('.detail')).toBeNull();
  });

  it('drops a detail response after closing and keeps the favorite filter in sync', async () => {
    library.page = { hasMore: false, items: [card(4, 'Cancion', null, true)] };
    let releaseDetail: (detail: LibraryDetail) => void = () => undefined;
    library.detailHandler = () =>
      new Promise((resolve) => {
        releaseDetail = resolve;
      });
    const fixture = TestBed.createComponent(LibraryViewComponent);
    fixture.componentRef.setInput('library', LIBRARIES[0]);
    await fixture.whenStable();
    const element = fixture.nativeElement as HTMLElement;
    element.querySelector<HTMLButtonElement>('button.open-card')!.click();
    fixture.detectChanges();
    element.querySelector<HTMLButtonElement>('.detail-back')!.click();
    fixture.detectChanges();
    releaseDetail(detailOf(4, 'unknown'));
    await fixture.whenStable();
    expect(element.querySelector('.detail')).toBeNull();
    expect(element.textContent).not.toContain('Estado no comprobado');

    library.detailHandler = (request) => Promise.resolve({ ...detailOf(request.id, 'available'), favorite: true });
    element.querySelector<HTMLButtonElement>('button.open-card')!.click();
    await fixture.whenStable();
    const favorites = [...element.querySelectorAll('button')].find((button) =>
      button.textContent?.includes('Favoritos'),
    ) as HTMLButtonElement;
    favorites.click();
    await fixture.whenStable();
    let releaseFavorite: (value: boolean) => void = () => undefined;
    library.favoriteHandler = () =>
      new Promise((resolve) => {
        releaseFavorite = resolve;
      });
    library.page = { hasMore: false, items: [] };
    element.querySelector<HTMLButtonElement>('.detail button.favorite')!.click();
    [...element.querySelectorAll('button')].find((button) => button.textContent?.includes('Lista'))!.click();
    fixture.detectChanges();
    releaseFavorite(false);
    await fixture.whenStable();
    expect(element.querySelector('.detail')).not.toBeNull();
    expect(element.querySelector('.detail button.favorite')?.getAttribute('aria-pressed')).toBe('false');
    expect(element.querySelector('.detail')?.textContent).toContain('Genero 4');
    element.querySelector<HTMLButtonElement>('.detail-back')!.click();
    await fixture.whenStable();
    expect(element.textContent).toContain('Ningún favorito en esta biblioteca');
    expect(library.calls.at(-1)?.favoritesOnly).toBe(true);
  });

  it('leaves the detail open when Escape belongs to the import panel', async () => {
    library.page = { hasMore: false, items: [card(4, 'Cancion', null)] };
    const fixture = TestBed.createComponent(LibraryViewComponent);
    fixture.componentRef.setInput('library', LIBRARIES[0]);
    await fixture.whenStable();
    const element = fixture.nativeElement as HTMLElement;
    element.querySelector<HTMLButtonElement>('button.open-card')!.click();
    await fixture.whenStable();
    element.querySelector<HTMLButtonElement>('.import-button')!.click();
    await fixture.whenStable();
    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    fixture.detectChanges();
    expect(element.querySelector('.detail')).not.toBeNull();
    expect(element.querySelector('.import-panel')).not.toBeNull();

    element.querySelector<HTMLButtonElement>('.import-panel .text-button')!.click();
    await fixture.whenStable();
    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    await fixture.whenStable();
    expect(element.querySelector('.detail')).toBeNull();
    expect(element.querySelector('.cards')).not.toBeNull();
  });

  it('keeps the active search when the detail closes and reloads it after a title change', async () => {
    library.page = { hasMore: false, items: [card(2, 'Cancion', 'embedded/2.jpg')] };
    const fixture = TestBed.createComponent(LibraryViewComponent);
    fixture.componentRef.setInput('library', LIBRARIES[0]);
    await fixture.whenStable();
    const element = fixture.nativeElement as HTMLElement;
    const search = element.querySelector('input[type="search"]') as HTMLInputElement;
    search.value = 'Cancion';
    search.dispatchEvent(new Event('input'));
    await new Promise((resolve) => setTimeout(resolve, 320));
    fixture.detectChanges();
    element.querySelector<HTMLButtonElement>('button.open-card')!.click();
    await fixture.whenStable();
    element.querySelector<HTMLButtonElement>('.detail-back')!.click();
    await fixture.whenStable();
    expect(element.querySelector<HTMLInputElement>('input[type="search"]')?.value).toBe('Cancion');
    expect(library.calls.at(-1)?.query).toBe('Cancion');

    element.querySelector<HTMLButtonElement>('button.open-card')!.click();
    await fixture.whenStable();
    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    await fixture.whenStable();
    expect(element.querySelector('.detail')).toBeNull();
    expect(element.querySelector<HTMLInputElement>('input[type="search"]')?.value).toBe('Cancion');
    expect(library.calls.at(-1)?.query).toBe('Cancion');

    element.querySelector<HTMLButtonElement>('button.open-card')!.click();
    await fixture.whenStable();
    element.querySelector<HTMLButtonElement>('.edit-card')!.click();
    fixture.detectChanges();
    const title = [...element.querySelectorAll('label')].find((label) => label.textContent?.includes('Título'))!
      .querySelector('input') as HTMLInputElement;
    title.value = 'Otra';
    title.dispatchEvent(new Event('input'));
    fixture.detectChanges();
    const before = library.calls.length;
    [...element.querySelectorAll('button')]
      .find((button) => button.textContent?.replace(/\s+/g, ' ').trim() === 'Guardar')!
      .click();
    await fixture.whenStable();
    fixture.detectChanges();
    expect(library.updateCalls.at(-1)?.title).toBe('Otra');
    expect(library.updateCalls.at(-1)?.baseTitle).toBe('Cancion');
    expect(library.calls.length).toBeGreaterThan(before);
    expect(library.calls.at(-1)?.query).toBe('Cancion');
    expect(library.calls.at(-1)?.cursor).toBeNull();
    expect(element.querySelector<HTMLInputElement>('input[type="search"]')?.value).toBe('Cancion');
  });

  it('keeps the list when only the description changes', async () => {
    library.page = { hasMore: false, items: [card(2, 'Cancion', null)] };
    const fixture = TestBed.createComponent(LibraryViewComponent);
    fixture.componentRef.setInput('library', LIBRARIES[1]);
    await fixture.whenStable();
    const element = fixture.nativeElement as HTMLElement;
    element.querySelector<HTMLButtonElement>('button.open-card')!.click();
    await fixture.whenStable();
    element.querySelector<HTMLButtonElement>('.edit-card')!.click();
    fixture.detectChanges();
    const area = element.querySelector('textarea') as HTMLTextAreaElement;
    area.value = 'Solo la descripción\nÑ 🎵';
    area.dispatchEvent(new Event('input'));
    fixture.detectChanges();
    const before = library.calls.length;
    [...element.querySelectorAll('button')]
      .find((button) => button.textContent?.replace(/\s+/g, ' ').trim() === 'Guardar')!
      .click();
    await fixture.whenStable();
    fixture.detectChanges();
    expect(library.updateCalls.at(-1)?.description).toBe('Solo la descripción\nÑ 🎵');
    expect(library.updateCalls.at(-1)?.library).toBe('video');
    expect(library.calls.length).toBe(before);
    expect(element.querySelector('.detail-description')?.textContent).toBe('Solo la descripción\nÑ 🎵');
  });

  it('asks before discarding edits when changing library and then continues', async () => {
    library.page = { hasMore: false, items: [card(2, 'Cancion', null)] };
    const fixture = TestBed.createComponent(LibraryViewComponent);
    fixture.componentRef.setInput('library', LIBRARIES[0]);
    await fixture.whenStable();
    const element = fixture.nativeElement as HTMLElement;
    const navigation = TestBed.inject(NavigationService);
    element.querySelector<HTMLButtonElement>('button.open-card')!.click();
    await fixture.whenStable();
    element.querySelector<HTMLButtonElement>('.edit-card')!.click();
    fixture.detectChanges();
    const artist = [...element.querySelectorAll('label')].find((label) => label.textContent?.includes('Artista'))!
      .querySelector('input') as HTMLInputElement;
    artist.value = 'Nadie';
    artist.dispatchEvent(new Event('input'));
    fixture.detectChanges();
    navigation.select({ kind: 'playlist', id: 9 });
    fixture.detectChanges();
    expect(navigation.section()).toBe('music');
    expect(element.textContent).toContain('Hay cambios sin guardar.');
    expect(element.textContent).toContain('Seguir editando');
    [...element.querySelectorAll('button')]
      .find((button) => button.textContent?.replace(/\s+/g, ' ').trim() === 'Seguir editando')!
      .click();
    fixture.detectChanges();
    expect(artist.value).toBe('Nadie');

    navigation.select({ kind: 'playlist', id: 9 });
    fixture.detectChanges();
    [...element.querySelectorAll('button')]
      .find((button) => button.textContent?.replace(/\s+/g, ' ').trim() === 'Descartar cambios y continuar')!
      .click();
    fixture.detectChanges();
    expect(navigation.section()).toEqual({ kind: 'playlist', id: 9 });
    expect(library.updateCalls).toEqual([]);
  });

  it('updates the grid and the list when the cover changes without another query', async () => {
    library.page = { hasMore: false, items: [card(2, 'Cancion', 'embedded/2.jpg'), card(3, 'Otra', 'embedded/3.jpg')] };
    const fixture = TestBed.createComponent(LibraryViewComponent);
    fixture.componentRef.setInput('library', LIBRARIES[0]);
    await fixture.whenStable();
    const element = fixture.nativeElement as HTMLElement;
    element.querySelector<HTMLButtonElement>('button.open-card')!.click();
    await fixture.whenStable();
    fixture.detectChanges();
    const before = library.calls.length;
    [...element.querySelectorAll('button')]
      .find((button) => button.textContent?.replace(/\s+/g, ' ').trim() === 'Elegir portada')!
      .click();
    await fixture.whenStable();
    fixture.detectChanges();
    expect(library.calls.length).toBe(before);
    expect(element.querySelector('article img')?.getAttribute('src')).toBe('http://cover.localhost/user/nueva.png');
    expect(element.querySelectorAll('article')[1].querySelector('img')?.getAttribute('src')).toBe(
      'http://cover.localhost/embedded/3.jpg',
    );
    expect(element.querySelector('.detail-cover img')?.getAttribute('src')).toBe('http://cover.localhost/user/nueva.png');

    [...element.querySelectorAll('button')].find((button) => button.textContent?.includes('Lista'))!.click();
    fixture.detectChanges();
    expect(element.querySelector('.cards')?.getAttribute('data-view')).toBe('list');
    expect(element.querySelector('article img')?.getAttribute('src')).toBe('http://cover.localhost/user/nueva.png');
    expect(library.calls.length).toBe(before);
  });

  it('adds selected cards to a playlist of this library without changing search or favorites', async () => {
    library.page = { hasMore: false, items: [card(1, 'Canción A', null, true), card(2, 'Canción B', null)] };
    const fixture = TestBed.createComponent(LibraryViewComponent);
    fixture.componentRef.setInput('library', LIBRARIES[0]);
    await fixture.whenStable();
    const element = fixture.nativeElement as HTMLElement;
    const search = element.querySelector<HTMLInputElement>('input[type="search"]')!;
    search.value = 'Canción';
    search.dispatchEvent(new Event('input'));
    await new Promise((resolve) => setTimeout(resolve, 350));
    await fixture.whenStable();
    const favorites = [...element.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Favoritos')!;
    favorites.click();
    fixture.detectChanges();
    await fixture.whenStable();
    const before = library.calls.length;
    [...element.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Añadir a playlist')!.click();
    await fixture.whenStable();
    fixture.detectChanges();
    element.querySelector<HTMLButtonElement>('[aria-label="Seleccionar Canción A"]')!.click();
    fixture.detectChanges();
    [...element.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Añadir')!.click();
    await fixture.whenStable();
    fixture.detectChanges();
    expect(added).toEqual([{ playlistId: 7, mediaItemIds: [1] }]);
    expect(search.value).toBe('Canción');
    expect(favorites.getAttribute('aria-pressed')).toBe('true');
    expect(library.calls.length).toBe(before);
  });

  it('asks before discarding edits when switching to collections and then continues', async () => {
    library.page = { hasMore: false, items: [card(2, 'Cancion', null)] };
    const fixture = TestBed.createComponent(LibraryViewComponent);
    fixture.componentRef.setInput('library', LIBRARIES[0]);
    await fixture.whenStable();
    const element = fixture.nativeElement as HTMLElement;
    element.querySelector<HTMLButtonElement>('button.open-card')!.click();
    await fixture.whenStable();
    element.querySelector<HTMLButtonElement>('.edit-card')!.click();
    fixture.detectChanges();
    const artist = [...element.querySelectorAll('label')].find((label) => label.textContent?.includes('Artista'))!
      .querySelector('input') as HTMLInputElement;
    artist.value = 'Nadie';
    artist.dispatchEvent(new Event('input'));
    fixture.detectChanges();
    [...element.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Colecciones')!.click();
    fixture.detectChanges();
    expect(element.textContent).toContain('Hay cambios sin guardar.');
    expect(element.querySelector('.library-pane')?.hasAttribute('hidden')).toBe(false);
    [...element.querySelectorAll('button')]
      .find((button) => button.textContent?.replace(/\s+/g, ' ').trim() === 'Seguir editando')!
      .click();
    fixture.detectChanges();
    expect(artist.value).toBe('Nadie');

    [...element.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Colecciones')!.click();
    fixture.detectChanges();
    [...element.querySelectorAll('button')]
      .find((button) => button.textContent?.replace(/\s+/g, ' ').trim() === 'Descartar cambios y continuar')!
      .click();
    fixture.detectChanges();
    await fixture.whenStable();
    await new Promise((resolve) => setTimeout(resolve, 0));
    fixture.detectChanges();
    expect(element.querySelector('.library-pane')?.hasAttribute('hidden')).toBe(true);
    expect(element.textContent).toContain('Saga');
    expect(library.updateCalls).toEqual([]);
  });

  it('keeps search, favorites and loaded cards when switching to collections', async () => {
    library.page = { hasMore: false, items: [card(1, 'Canción A', null, true)] };
    const fixture = TestBed.createComponent(LibraryViewComponent);
    fixture.componentRef.setInput('library', LIBRARIES[0]);
    await fixture.whenStable();
    const element = fixture.nativeElement as HTMLElement;
    const search = element.querySelector<HTMLInputElement>('input[type="search"]')!;
    search.value = 'Canción';
    search.dispatchEvent(new Event('input'));
    await new Promise((resolve) => setTimeout(resolve, 350));
    await fixture.whenStable();
    [...element.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Favoritos')!.click();
    fixture.detectChanges();
    await fixture.whenStable();
    const before = library.calls.length;
    [...element.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Colecciones')!.click();
    fixture.detectChanges();
    await fixture.whenStable();
    await new Promise((resolve) => setTimeout(resolve, 0));
    fixture.detectChanges();
    expect(element.querySelector('.library-pane')?.hasAttribute('hidden')).toBe(true);
    expect(element.textContent).toContain('Saga');
    [...element.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Biblioteca')!.click();
    fixture.detectChanges();
    await fixture.whenStable();
    expect(search.value).toBe('Canción');
    expect([...element.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Favoritos')?.getAttribute('aria-pressed')).toBe('true');
    expect(element.textContent).toContain('Canción A');
    expect(library.calls.length).toBe(before);
  });

  it('adds selected cards to a collection of this library without changing search or favorites', async () => {
    library.page = { hasMore: false, items: [card(1, 'Canción A', null, true)] };
    const fixture = TestBed.createComponent(LibraryViewComponent);
    fixture.componentRef.setInput('library', LIBRARIES[0]);
    await fixture.whenStable();
    const element = fixture.nativeElement as HTMLElement;
    const search = element.querySelector<HTMLInputElement>('input[type="search"]')!;
    search.value = 'Canción';
    search.dispatchEvent(new Event('input'));
    await new Promise((resolve) => setTimeout(resolve, 350));
    await fixture.whenStable();
    [...element.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Favoritos')!.click();
    fixture.detectChanges();
    await fixture.whenStable();
    const before = library.calls.length;
    [...element.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Añadir a colección')!.click();
    await fixture.whenStable();
    fixture.detectChanges();
    element.querySelector<HTMLButtonElement>('[aria-label="Seleccionar Canción A"]')!.click();
    fixture.detectChanges();
    [...element.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Añadir')!.click();
    await fixture.whenStable();
    fixture.detectChanges();
    expect(addedToCollection).toEqual([{ collectionId: 4, mediaItemIds: [1] }]);
    expect(search.value).toBe('Canción');
    expect(library.calls.length).toBe(before);
  });

  it('shows collections in list or grid and asks for the year order', async () => {
    library.page = { hasMore: false, items: [card(1, 'Canción A', null, true)] };
    const fixture = TestBed.createComponent(LibraryViewComponent);
    fixture.componentRef.setInput('library', LIBRARIES[0]);
    await fixture.whenStable();
    const element = fixture.nativeElement as HTMLElement;
    [...element.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Colecciones')!.click();
    fixture.detectChanges();
    await fixture.whenStable();
    await new Promise((resolve) => setTimeout(resolve, 0));
    fixture.detectChanges();
    const collectionsPane = element.querySelector('app-library-collections')!;
    expect(collectionsPane.querySelector('.cards')?.getAttribute('data-view')).toBe('grid');
    [...collectionsPane.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Lista')!.click();
    fixture.detectChanges();
    expect(collectionsPane.querySelector('.cards')?.getAttribute('data-view')).toBe('list');
    collectionsPane.querySelector<HTMLButtonElement>('[aria-label="Abrir Saga"]')!.click();
    fixture.detectChanges();
    await fixture.whenStable();
    await new Promise((resolve) => setTimeout(resolve, 0));
    fixture.detectChanges();
    const collectionView = element.querySelector('app-collection-view')!;
    expect(collectionView.textContent).toContain('Canción A');
    expect(collectionView.querySelector('.cards')?.getAttribute('data-view')).toBe('grid');
    [...collectionView.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Año')!.click();
    fixture.detectChanges();
    await fixture.whenStable();
    await new Promise((resolve) => setTimeout(resolve, 0));
    fixture.detectChanges();
    expect(collectionLists.at(-1)).toEqual({ collectionId: 4, sort: 'year', cursor: null });
    [...collectionView.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Lista')!.click();
    fixture.detectChanges();
    expect(collectionView.querySelector('.cards')?.getAttribute('data-view')).toBe('list');
  });

  it('removing a card from a collection leaves it in the library', async () => {
    library.page = { hasMore: false, items: [card(1, 'Canción A', null, true)] };
    const fixture = TestBed.createComponent(LibraryViewComponent);
    fixture.componentRef.setInput('library', LIBRARIES[0]);
    await fixture.whenStable();
    const element = fixture.nativeElement as HTMLElement;
    [...element.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Colecciones')!.click();
    fixture.detectChanges();
    await fixture.whenStable();
    await new Promise((resolve) => setTimeout(resolve, 0));
    fixture.detectChanges();
    element.querySelector<HTMLButtonElement>('[aria-label="Abrir Saga"]')!.click();
    fixture.detectChanges();
    await fixture.whenStable();
    await new Promise((resolve) => setTimeout(resolve, 0));
    fixture.detectChanges();
    element.querySelector<HTMLButtonElement>('[aria-label="Quitar Canción A"]')!.click();
    await fixture.whenStable();
    await new Promise((resolve) => setTimeout(resolve, 0));
    fixture.detectChanges();
    expect(element.querySelector('app-collection-view')?.textContent).not.toContain('Canción A');
    [...element.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Biblioteca')!.click();
    fixture.detectChanges();
    await fixture.whenStable();
    expect(element.querySelector('.library-pane')?.textContent).toContain('Canción A');
  });
});
