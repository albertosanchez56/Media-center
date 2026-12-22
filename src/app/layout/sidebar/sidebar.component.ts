import {
  ChangeDetectionStrategy,
  Component,
  DestroyRef,
  OnInit,
  inject,
  isDevMode,
  signal,
} from '@angular/core';
import { LIBRARIES, LibraryId, Section, libraryName, playlistSection, sameSection } from '../../navigation/navigation';
import { NavigationService } from '../../navigation/navigation.service';
import { PlaylistCatalog } from '../../playlists/playlist-catalog';
import {
  PLAYLIST_NAME_LIMIT,
  Playlist,
  playlistNameLength,
} from '../../playlists/playlist-transport';
import { EmptyStateComponent } from '../../shared/empty-state/empty-state.component';
import { IconComponent } from '../../shared/icon/icon.component';

@Component({
  selector: 'app-sidebar',
  imports: [IconComponent, EmptyStateComponent],
  templateUrl: './sidebar.component.html',
  styleUrl: './sidebar.component.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SidebarComponent implements OnInit {
  private readonly navigation = inject(NavigationService);
  private readonly catalog = inject(PlaylistCatalog);
  private readonly destroyRef = inject(DestroyRef);

  protected readonly libraries = LIBRARIES;
  protected readonly section = this.navigation.section;
  protected readonly showDiagnostics = isDevMode();
  protected readonly playlists = this.catalog.playlists;
  protected readonly catalogError = this.catalog.error;
  protected readonly busy = this.catalog.busy;
  protected readonly creating = signal(false);
  protected readonly draft = signal('');
  protected readonly draftLibrary = signal<LibraryId>('music');
  protected readonly formError = signal<string | null>(null);
  protected readonly narrow = signal(false);
  protected readonly flyout = signal(false);
  protected readonly expanded = signal<Record<LibraryId | 'none', boolean>>({
    music: true,
    video: true,
    movie: true,
    none: true,
  });

  ngOnInit(): void {
    this.catalog.load();
    const media = window.matchMedia('(max-width: 899px)');
    const sync = () => {
      this.narrow.set(media.matches);
      if (!media.matches) {
        this.flyout.set(false);
      }
    };
    sync();
    media.addEventListener('change', sync);
    this.destroyRef.onDestroy(() => media.removeEventListener('change', sync));
  }

  protected select(section: Section): void {
    this.navigation.select(section);
    this.flyout.set(false);
  }

  protected openPlaylist(id: number): void {
    this.select(playlistSection(id));
  }

  protected isPlaylist(id: number): boolean {
    return sameSection(this.section(), playlistSection(id));
  }

  protected toggleFlyout(): void {
    this.flyout.update((open) => !open);
  }

  protected startCreate(): void {
    const library = this.navigation.currentLibrary()?.id ?? 'music';
    this.draftLibrary.set(library);
    this.draft.set('');
    this.formError.set(null);
    this.creating.set(true);
    this.flyout.set(true);
  }

  protected cancelCreate(): void {
    this.creating.set(false);
    this.formError.set(null);
  }

  protected onDraft(event: Event): void {
    const target = event.target;
    this.draft.set(target instanceof HTMLInputElement ? target.value : '');
  }

  protected onLibrary(event: Event): void {
    const target = event.target;
    const value = target instanceof HTMLSelectElement ? target.value : '';
    if (value === 'music' || value === 'video' || value === 'movie') {
      this.draftLibrary.set(value);
    }
  }

  protected async saveCreate(): Promise<void> {
    if (this.busy()) {
      return;
    }
    const name = this.draft().trim();
    if (name === '') {
      this.formError.set('El nombre de la playlist no puede estar vacío.');
      return;
    }
    if (name.includes('\n') || name.includes('\r')) {
      this.formError.set('El nombre de la playlist tiene que ser una sola línea.');
      return;
    }
    if (playlistNameLength(name) > PLAYLIST_NAME_LIMIT) {
      this.formError.set('El nombre de la playlist es demasiado largo.');
      return;
    }
    const created = await this.catalog.create(name, this.draftLibrary());
    if (created !== null) {
      this.creating.set(false);
      this.formError.set(null);
      this.expandGroup(created.library ?? 'none');
    }
  }

  protected playlistsIn(library: LibraryId | null): Playlist[] {
    return this.playlists().filter((playlist) => playlist.library === library);
  }

  protected unassignedPlaylists(): Playlist[] {
    return this.playlistsIn(null);
  }

  protected isExpanded(group: LibraryId | 'none'): boolean {
    return this.expanded()[group];
  }

  protected toggleGroup(group: LibraryId | 'none'): void {
    this.expanded.update((state) => ({ ...state, [group]: !state[group] }));
  }

  protected playlistLabel(playlist: Playlist): string {
    const library = playlist.library === null ? 'Sin biblioteca' : libraryName(playlist.library);
    const repeated = this.playlists().filter(
      (other) => other.name === playlist.name && other.library === playlist.library,
    ).length > 1;
    return repeated ? `${playlist.name}, ${library}, ${playlist.id}` : `${playlist.name}, ${library}`;
  }

  private expandGroup(group: LibraryId | 'none'): void {
    this.expanded.update((state) => ({ ...state, [group]: true }));
  }
}
