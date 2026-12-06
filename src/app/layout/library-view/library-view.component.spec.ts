import { TestBed } from '@angular/core/testing';
import { FileDialog } from '../../import/file-dialog';
import { ImportTransport } from '../../import/import-transport';
import { ImportSession } from '../../import/import-session';
import {
  FavoriteRequest,
  LibraryCard,
  LibraryListRequest,
  LibraryPage,
  LibraryTransport,
} from '../../library/library-transport';
import { LIBRARIES } from '../../navigation/navigation';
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

  beforeEach(async () => {
    library = new FakeLibrary();
    await TestBed.configureTestingModule({
      imports: [LibraryViewComponent],
      providers: [
        { provide: FileDialog, useValue: dialog },
        { provide: LibraryTransport, useValue: library },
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
});
