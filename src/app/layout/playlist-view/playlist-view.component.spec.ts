import { TestBed } from '@angular/core/testing';
import { LibraryTransport } from '../../library/library-transport';
import { NavigationService } from '../../navigation/navigation.service';
import { playlistSection } from '../../navigation/navigation';
import { PlaylistCatalog } from '../../playlists/playlist-catalog';
import {
  Playlist,
  PlaylistAppearance,
  PlaylistItemsAddRequest,
  PlaylistItemsRemoveRequest,
  PlaylistItemsReorderRequest,
  PlaylistTransport,
} from '../../playlists/playlist-transport';
import { PlaylistViewComponent } from './playlist-view.component';

function appearance(id: number, mediaItemId: number, title: string, position: number): PlaylistAppearance {
  return {
    id,
    mediaItemId,
    position,
    title,
    artist: 'Artista',
    album: '',
    durationMs: null,
    cover: null,
  };
}

class FakePlaylists extends PlaylistTransport {
  rows: Playlist[] = [{ id: 5, name: 'Viaje', library: 'movie' }];
  items: PlaylistAppearance[] = [
    appearance(11, 3, 'Canción A', 0),
    appearance(12, 4, 'Canción B', 1),
    appearance(13, 3, 'Canción A', 2),
  ];
  removed: number[] = [];
  lastReorder: PlaylistItemsReorderRequest | null = null;
  lastAdd: PlaylistItemsAddRequest | null = null;

  list(): Promise<Playlist[]> {
    return Promise.resolve(this.rows);
  }

  create(): Promise<Playlist> {
    return Promise.reject('no');
  }

  rename(request: { id: number; name: string }): Promise<Playlist> {
    const renamed = { id: request.id, name: request.name.trim(), library: 'movie' as const };
    this.rows = [renamed];
    return Promise.resolve(renamed);
  }

  remove(id: number): Promise<void> {
    this.removed.push(id);
    this.rows = [];
    return Promise.resolve();
  }

  listItems(): Promise<PlaylistAppearance[]> {
    return Promise.resolve(this.items);
  }

  addItems(request: PlaylistItemsAddRequest): Promise<PlaylistAppearance[]> {
    this.lastAdd = request;
    return Promise.resolve(this.items);
  }

  removeItem(request: PlaylistItemsRemoveRequest): Promise<PlaylistAppearance[]> {
    this.items = this.items.filter((item) => item.id !== request.appearanceId);
    return Promise.resolve(this.items);
  }

  reorderItems(request: PlaylistItemsReorderRequest): Promise<PlaylistAppearance[]> {
    this.lastReorder = request;
    this.items = request.appearanceIds.map(
      (id, position) => ({ ...this.items.find((item) => item.id === id)!, position }),
    );
    return Promise.resolve(this.items);
  }
}

describe('PlaylistViewComponent', () => {
  let transport: FakePlaylists;

  beforeEach(async () => {
    transport = new FakePlaylists();
    await TestBed.configureTestingModule({
      imports: [PlaylistViewComponent],
      providers: [
        { provide: PlaylistTransport, useValue: transport },
        {
          provide: LibraryTransport,
          useValue: {
            list: () =>
              Promise.resolve({
                items: [{ id: 3, title: 'Canción A', artist: 'Artista', album: '', durationMs: null, favorite: false, cover: null }],
                hasMore: false,
              }),
          },
        },
      ],
    }).compileComponents();
    const catalog = TestBed.inject(PlaylistCatalog);
    catalog.load();
    await Promise.resolve();
  });

  async function render() {
    const fixture = TestBed.createComponent(PlaylistViewComponent);
    fixture.componentRef.setInput('playlistId', 5);
    await fixture.whenStable();
    fixture.detectChanges();
    await fixture.whenStable();
    fixture.detectChanges();
    return fixture;
  }

  it('renames the open playlist and updates the title', async () => {
    const fixture = await render();
    const element = fixture.nativeElement as HTMLElement;
    [...element.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Renombrar')!.click();
    fixture.detectChanges();
    const input = element.querySelector('input') as HTMLInputElement;
    input.value = 'Estrenos';
    input.dispatchEvent(new Event('input'));
    [...element.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Guardar nombre')!.click();
    await fixture.whenStable();
    fixture.detectChanges();
    expect(element.querySelector('h1')?.textContent).toBe('Estrenos');
  });

  it('asks with the name and the library, and cancel does not delete', async () => {
    const fixture = await render();
    const element = fixture.nativeElement as HTMLElement;
    [...element.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Eliminar')!.click();
    fixture.detectChanges();
    expect(element.textContent).toContain('Viaje');
    expect(element.textContent).toContain('Películas');
    [...element.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Cancelar')!.click();
    fixture.detectChanges();
    expect(transport.removed).toEqual([]);
  });

  it('returns to the last library after deleting the open playlist', async () => {
    const navigation = TestBed.inject(NavigationService);
    navigation.select('movie');
    navigation.select(playlistSection(5));
    const fixture = await render();
    const element = fixture.nativeElement as HTMLElement;
    [...element.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Eliminar')!.click();
    fixture.detectChanges();
    [...element.querySelectorAll('button')]
      .find((button) => button.textContent?.trim() === 'Eliminar playlist')!
      .click();
    await fixture.whenStable();
    expect(transport.removed).toEqual([5]);
    expect(navigation.section()).toBe('movie');
  });

  it('shows repeated cards as distinct appearances', async () => {
    const fixture = await render();
    const element = fixture.nativeElement as HTMLElement;
    const rows = [...element.querySelectorAll('[data-appearance-id]')];
    expect(rows.map((row) => row.getAttribute('data-appearance-id'))).toEqual(['11', '12', '13']);
    expect(element.textContent).toContain('3 apariciones');
    expect(rows[0].textContent).toContain('Canción A');
    expect(rows[2].textContent).toContain('Canción A');
  });

  it('moves an appearance with the buttons and keeps appearance ids', async () => {
    const fixture = await render();
    const element = fixture.nativeElement as HTMLElement;
    element.querySelector<HTMLButtonElement>('[aria-label="Bajar Canción A, aparición 1"]')!.click();
    await fixture.whenStable();
    fixture.detectChanges();
    expect(transport.lastReorder?.previousIds).toEqual([11, 12, 13]);
    expect(transport.lastReorder?.appearanceIds).toEqual([12, 11, 13]);
  });

  it('removes only the chosen appearance', async () => {
    const fixture = await render();
    const element = fixture.nativeElement as HTMLElement;
    element.querySelector<HTMLButtonElement>('[aria-label="Quitar Canción A, aparición 1"]')!.click();
    await fixture.whenStable();
    fixture.detectChanges();
    expect([...element.querySelectorAll('[data-appearance-id]')].map((row) => row.getAttribute('data-appearance-id'))).toEqual([
      '12',
      '13',
    ]);
  });

  it('moves an appearance to the drop slot', async () => {
    const fixture = await render();
    const element = fixture.nativeElement as HTMLElement;
    const grip = element.querySelector<HTMLButtonElement>('[aria-label="Arrastrar Canción A, aparición 1"]')!;
    grip.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, button: 0 }));
    fixture.detectChanges();
    const last = element.querySelector('[data-appearance-id="13"]') as HTMLElement;
    const original = document.elementFromPoint;
    document.elementFromPoint = () => last;
    document.dispatchEvent(new PointerEvent('pointerup', { bubbles: true, clientX: 8, clientY: 8 }));
    document.elementFromPoint = original;
    await fixture.whenStable();
    expect(transport.lastReorder?.appearanceIds).toEqual([12, 13, 11]);
  });

  it('keeps a playlist without library read-only', async () => {
    transport.rows = [{ id: 5, name: 'Antigua', library: null }];
    TestBed.inject(PlaylistCatalog).load();
    await Promise.resolve();
    const fixture = await render();
    const element = fixture.nativeElement as HTMLElement;
    expect(element.textContent).toContain('No se modifica');
    expect([...element.querySelectorAll('button')].some((button) => button.textContent?.trim() === 'Añadir fichas')).toBe(
      false,
    );
    expect(element.querySelector('.grip')).toBeNull();
  });

  it('adds the selected cards from the picker', async () => {
    const fixture = await render();
    const element = fixture.nativeElement as HTMLElement;
    [...element.querySelectorAll('button')].find((button) => button.textContent?.trim() === 'Añadir fichas')!.click();
    fixture.detectChanges();
    await fixture.whenStable();
    fixture.detectChanges();
    element.querySelector<HTMLButtonElement>('[aria-label="Seleccionar Canción A"]')!.click();
    fixture.detectChanges();
    [...element.querySelectorAll('button')]
      .find((button) => button.textContent?.trim() === 'Añadir a la playlist')!
      .click();
    await fixture.whenStable();
    expect(transport.lastAdd).toEqual({ playlistId: 5, mediaItemIds: [3] });
  });
});
