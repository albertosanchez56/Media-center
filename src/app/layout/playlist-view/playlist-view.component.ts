import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import { libraryName } from '../../navigation/navigation';
import { NavigationService } from '../../navigation/navigation.service';
import { PlaylistCatalog } from '../../playlists/playlist-catalog';
import {
  PLAYLIST_NAME_LIMIT,
  playlistNameLength,
} from '../../playlists/playlist-transport';
import { IconComponent } from '../../shared/icon/icon.component';

@Component({
  selector: 'app-playlist-view',
  imports: [IconComponent],
  templateUrl: './playlist-view.component.html',
  styleUrl: './playlist-view.component.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PlaylistViewComponent {
  private readonly catalog = inject(PlaylistCatalog);
  private readonly navigation = inject(NavigationService);

  readonly playlistId = input.required<number>();

  protected readonly playlist = computed(() => this.catalog.byId(this.playlistId()) ?? null);
  protected readonly renaming = signal(false);
  protected readonly draft = signal('');
  protected readonly confirming = signal(false);
  protected readonly formError = signal<string | null>(null);
  protected readonly catalogError = this.catalog.error;
  protected readonly busy = this.catalog.busy;

  protected libraryLabel(): string {
    const library = this.playlist()?.library;
    return library === null || library === undefined ? 'Sin biblioteca' : libraryName(library);
  }

  protected startRename(): void {
    const playlist = this.playlist();
    if (playlist === null || playlist.library === null || this.busy()) {
      return;
    }
    this.draft.set(playlist.name);
    this.formError.set(null);
    this.confirming.set(false);
    this.renaming.set(true);
  }

  protected cancelRename(): void {
    this.renaming.set(false);
    this.formError.set(null);
  }

  protected onDraft(event: Event): void {
    const target = event.target;
    this.draft.set(target instanceof HTMLInputElement ? target.value : '');
  }

  protected async saveRename(): Promise<void> {
    const playlist = this.playlist();
    if (playlist === null || playlist.library === null || this.busy()) {
      return;
    }
    const name = this.draft().trim();
    const problem = nameProblem(name);
    if (problem !== null) {
      this.formError.set(problem);
      return;
    }
    const saved = await this.catalog.rename(playlist.id, name);
    if (saved !== null) {
      this.renaming.set(false);
      this.formError.set(null);
    }
  }

  protected askDelete(): void {
    const playlist = this.playlist();
    if (playlist === null || playlist.library === null || this.busy()) {
      return;
    }
    this.renaming.set(false);
    this.confirming.set(true);
  }

  protected cancelDelete(): void {
    this.confirming.set(false);
  }

  protected async confirmDelete(): Promise<void> {
    const playlist = this.playlist();
    if (playlist === null || playlist.library === null || this.busy()) {
      return;
    }
    const removed = await this.catalog.remove(playlist.id);
    if (removed) {
      this.confirming.set(false);
      this.navigation.returnToLibrary();
    }
  }
}

function nameProblem(name: string): string | null {
  if (name === '') {
    return 'El nombre de la playlist no puede estar vacío.';
  }
  if (name.includes('\n') || name.includes('\r')) {
    return 'El nombre de la playlist tiene que ser una sola línea.';
  }
  if (playlistNameLength(name) > PLAYLIST_NAME_LIMIT) {
    return 'El nombre de la playlist es demasiado largo.';
  }
  return null;
}
