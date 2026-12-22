import { ComponentFixture, TestBed } from '@angular/core/testing';
import { NavigationService } from '../../navigation/navigation.service';
import { playlistSection } from '../../navigation/navigation';
import { PlaylistCatalog } from '../../playlists/playlist-catalog';
import { Playlist, PlaylistTransport } from '../../playlists/playlist-transport';
import { SidebarComponent } from './sidebar.component';

class FakePlaylists extends PlaylistTransport {
  rows: Playlist[] = [];
  created: Playlist | null = null;
  failure: string | null = null;

  list(): Promise<Playlist[]> {
    return Promise.resolve(this.rows);
  }

  create(request: { name: string; library: 'music' | 'video' | 'movie' }): Promise<Playlist> {
    if (this.failure !== null) {
      return Promise.reject(this.failure);
    }
    this.created = { id: 4, name: request.name.trim(), library: request.library };
    this.rows = [...this.rows, this.created];
    return Promise.resolve(this.created);
  }

  rename(request: { id: number; name: string }): Promise<Playlist> {
    const current = this.rows.find((row) => row.id === request.id);
    if (current === undefined) {
      return Promise.reject('La playlist no existe.');
    }
    const renamed = { ...current, name: request.name.trim() };
    this.rows = this.rows.map((row) => (row.id === renamed.id ? renamed : row));
    return Promise.resolve(renamed);
  }

  remove(id: number): Promise<void> {
    this.rows = this.rows.filter((row) => row.id !== id);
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

describe('SidebarComponent', () => {
  let fixture: ComponentFixture<SidebarComponent>;
  let element: HTMLElement;
  let playlists: FakePlaylists;
  let narrow = false;

  beforeEach(async () => {
    narrow = false;
    playlists = new FakePlaylists();
    vi.stubGlobal('matchMedia', () => ({
      matches: narrow,
      addEventListener(): void {},
      removeEventListener(): void {},
    }));
    await TestBed.configureTestingModule({
      imports: [SidebarComponent],
      providers: [{ provide: PlaylistTransport, useValue: playlists }],
    }).compileComponents();
  });

  afterEach(() => vi.unstubAllGlobals());

  async function render(): Promise<void> {
    fixture = TestBed.createComponent(SidebarComponent);
    await fixture.whenStable();
    fixture.detectChanges();
    element = fixture.nativeElement as HTMLElement;
  }

  function libraryButtons(): HTMLButtonElement[] {
    return Array.from(
      element.querySelectorAll<HTMLButtonElement>('nav[aria-label="Bibliotecas"] button'),
    );
  }

  function group(library: string): HTMLElement {
    return element.querySelector(`[data-library="${library}"]`) as HTMLElement;
  }

  function groupNames(library: string): string[] {
    return [...group(library).querySelectorAll<HTMLButtonElement>('.playlist-list button')].map(
      (button) => button.querySelector('.label')?.textContent?.trim() ?? '',
    );
  }

  it('should list the three libraries with accessible names', async () => {
    await render();
    const names = libraryButtons().map((button) => button.textContent?.trim());
    expect(names).toEqual(['Música', 'Vídeos', 'Películas']);
  });

  it('should mark the selected library as current', async () => {
    await render();
    const [music, video] = libraryButtons();
    expect(music.getAttribute('aria-current')).toBe('page');

    video.click();
    await fixture.whenStable();

    expect(TestBed.inject(NavigationService).section()).toBe('video');
    expect(video.getAttribute('aria-current')).toBe('page');
    expect(music.getAttribute('aria-current')).toBeNull();
  });

  it('should show an empty playlists section with a create action', async () => {
    await render();
    const section = element.querySelector('.playlists') as HTMLElement;
    expect(section.textContent).toContain('Todavía no hay playlists');
    expect(section.querySelector('.create-playlist')).not.toBeNull();
  });

  it('preselects the visible library in the create form', async () => {
    await render();
    libraryButtons()[1].click();
    await fixture.whenStable();
    fixture.detectChanges();
    element.querySelector<HTMLButtonElement>('.create-playlist')!.click();
    fixture.detectChanges();
    const select = element.querySelector<HTMLSelectElement>('.create-form select')!;
    expect(select.value).toBe('video');
    expect(select.selectedOptions[0]?.textContent?.trim()).toBe('Vídeos');
  });

  it('creates a playlist and shows it immediately', async () => {
    await render();
    element.querySelector<HTMLButtonElement>('.create-playlist')!.click();
    fixture.detectChanges();
    const name = element.querySelector<HTMLInputElement>('.create-form input')!;
    name.value = 'Viaje';
    name.dispatchEvent(new Event('input'));
    element.querySelector<HTMLButtonElement>('.create-form button[type="submit"]')!.click();
    await fixture.whenStable();
    fixture.detectChanges();
    expect(playlists.created?.name).toBe('Viaje');
    expect(groupNames('music')).toEqual(['Viaje']);
    expect(groupNames('video')).toEqual([]);
  });

  it('does not call Rust when the name is empty', async () => {
    await render();
    element.querySelector<HTMLButtonElement>('.create-playlist')!.click();
    fixture.detectChanges();
    element.querySelector<HTMLButtonElement>('.create-form button[type="submit"]')!.click();
    await fixture.whenStable();
    fixture.detectChanges();
    expect(playlists.created).toBeNull();
    expect(element.textContent).toContain('El nombre de la playlist no puede estar vacío.');
  });

  it('keeps the menu unchanged when saving fails', async () => {
    playlists.failure = 'No se ha podido guardar la playlist.';
    await render();
    element.querySelector<HTMLButtonElement>('.create-playlist')!.click();
    fixture.detectChanges();
    const name = element.querySelector<HTMLInputElement>('.create-form input')!;
    name.value = 'Viaje';
    name.dispatchEvent(new Event('input'));
    element.querySelector<HTMLButtonElement>('.create-form button[type="submit"]')!.click();
    await fixture.whenStable();
    fixture.detectChanges();
    expect(groupNames('music')).toEqual([]);
    expect(element.textContent).toContain('No se ha podido guardar la playlist.');
  });

  it('opens a playlist by its identifier when two names match', async () => {
    playlists.rows = [
      { id: 2, name: 'Viaje', library: 'music' },
      { id: 3, name: 'Viaje', library: 'music' },
    ];
    await render();
    const buttons = group('music').querySelectorAll<HTMLButtonElement>('.playlist-list button');
    expect(buttons[0].getAttribute('aria-label')).toBe('Viaje, Música, 2');
    expect(buttons[1].getAttribute('aria-label')).toBe('Viaje, Música, 3');
    buttons[1].click();
    expect(TestBed.inject(NavigationService).section()).toEqual(playlistSection(3));
  });

  it('groups playlists by library and keeps repeated names apart', async () => {
    playlists.rows = [
      { id: 5, name: 'zeta', library: 'music' },
      { id: 2, name: 'Viaje', library: 'video' },
      { id: 4, name: 'Viaje', library: 'music' },
      { id: 1, name: 'Alfa', library: 'music' },
      { id: 3, name: 'Noche', library: 'movie' },
    ];
    await render();
    expect(groupNames('music')).toEqual(['Alfa', 'Viaje', 'zeta']);
    expect(groupNames('video')).toEqual(['Viaje']);
    expect(groupNames('movie')).toEqual(['Noche']);
    expect(group('music').textContent).not.toContain('Noche');
    const videoViaje = group('video').querySelector<HTMLButtonElement>('.playlist-list button')!;
    expect(group('music').querySelectorAll('.playlist-list button')[1].getAttribute('aria-label')).toBe(
      'Viaje, Música',
    );
    expect(videoViaje.getAttribute('aria-label')).toBe('Viaje, Vídeos');
    expect(videoViaje.getAttribute('title')).toBe('Viaje, Vídeos');
    videoViaje.click();
    expect(TestBed.inject(NavigationService).currentPlaylistId()).toBe(2);
  });

  it('keeps every library group visible after changing section', async () => {
    playlists.rows = [
      { id: 1, name: 'Viaje', library: 'music' },
      { id: 2, name: 'Noche', library: 'video' },
      { id: 3, name: 'Sala', library: 'movie' },
    ];
    await render();
    libraryButtons()[2].click();
    await fixture.whenStable();
    fixture.detectChanges();
    expect(groupNames('music')).toEqual(['Viaje']);
    expect(groupNames('video')).toEqual(['Noche']);
    expect(groupNames('movie')).toEqual(['Sala']);
  });

  it('expands and collapses each group on its own', async () => {
    playlists.rows = [
      { id: 1, name: 'Viaje', library: 'music' },
      { id: 2, name: 'Noche', library: 'video' },
    ];
    await render();
    const musicToggle = group('music').querySelector<HTMLButtonElement>('.group-toggle')!;
    const videoToggle = group('video').querySelector<HTMLButtonElement>('.group-toggle')!;
    expect(musicToggle.getAttribute('aria-expanded')).toBe('true');
    musicToggle.click();
    fixture.detectChanges();
    expect(musicToggle.getAttribute('aria-expanded')).toBe('false');
    expect(group('music').querySelector('.playlist-list')).toBeNull();
    expect(groupNames('video')).toEqual(['Noche']);
    videoToggle.click();
    fixture.detectChanges();
    expect(group('video').querySelector('.playlist-list')).toBeNull();
    musicToggle.click();
    fixture.detectChanges();
    expect(groupNames('music')).toEqual(['Viaje']);
    expect(group('video').querySelector('.playlist-list')).toBeNull();
  });

  it('places a new playlist in its library group', async () => {
    await render();
    libraryButtons()[1].click();
    await fixture.whenStable();
    fixture.detectChanges();
    element.querySelector<HTMLButtonElement>('.create-playlist')!.click();
    fixture.detectChanges();
    const name = element.querySelector<HTMLInputElement>('.create-form input')!;
    name.value = 'Noche';
    name.dispatchEvent(new Event('input'));
    element.querySelector<HTMLButtonElement>('.create-form button[type="submit"]')!.click();
    await fixture.whenStable();
    fixture.detectChanges();
    expect(playlists.created?.library).toBe('video');
    expect(groupNames('video')).toEqual(['Noche']);
    expect(groupNames('music')).toEqual([]);
  });

  it('updates the matching group after rename and delete', async () => {
    playlists.rows = [
      { id: 1, name: 'Viaje', library: 'music' },
      { id: 2, name: 'Noche', library: 'video' },
      { id: 3, name: 'Sala', library: 'movie' },
    ];
    await render();
    const catalog = TestBed.inject(PlaylistCatalog);
    await catalog.rename(2, 'Noche larga');
    fixture.detectChanges();
    expect(groupNames('video')).toEqual(['Noche larga']);
    expect(groupNames('music')).toEqual(['Viaje']);
    expect(groupNames('movie')).toEqual(['Sala']);
    await catalog.remove(2);
    fixture.detectChanges();
    expect(groupNames('video')).toEqual([]);
    expect(groupNames('music')).toEqual(['Viaje']);
    expect(groupNames('movie')).toEqual(['Sala']);
  });

  it('opens the playlist names from the narrow menu', async () => {
    narrow = true;
    playlists.rows = [
      { id: 2, name: 'Viaje largo de verano', library: 'music' },
      { id: 3, name: 'Noche', library: 'video' },
    ];
    await render();
    expect(element.querySelector('.playlists-body')?.classList.contains('flyout-open')).toBe(false);
    element.querySelector<HTMLButtonElement>('.flyout-toggle')!.click();
    fixture.detectChanges();
    const panel = element.querySelector('.playlists-body') as HTMLElement;
    expect(panel.classList.contains('flyout-open')).toBe(true);
    expect(panel.textContent).toContain('Música');
    expect(panel.textContent).toContain('Vídeos');
    expect(panel.textContent).toContain('Películas');
    expect(panel.textContent).toContain('Viaje largo de verano');
    expect(panel.textContent).toContain('Noche');
    const viaje = [...panel.querySelectorAll<HTMLButtonElement>('.playlist-list button')].find((button) =>
      button.textContent?.includes('Viaje largo de verano'),
    )!;
    expect(viaje.getAttribute('title')).toBe('Viaje largo de verano, Música');
    viaje.click();
    expect(TestBed.inject(NavigationService).currentPlaylistId()).toBe(2);
  });

  it('should offer the diagnostics entry in development mode', async () => {
    await render();
    expect(element.querySelector('.diagnostics')?.textContent).toContain('Diagnóstico');
  });
});
