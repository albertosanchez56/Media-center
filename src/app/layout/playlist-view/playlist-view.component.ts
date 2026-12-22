import {
  ChangeDetectionStrategy,
  Component,
  HostListener,
  computed,
  effect,
  inject,
  input,
  signal,
} from '@angular/core';
import { displayTitle } from '../../library/library-card';
import { LIBRARIES, libraryName } from '../../navigation/navigation';
import { NavigationService } from '../../navigation/navigation.service';
import { PlaylistCatalog } from '../../playlists/playlist-catalog';
import { PlaylistItemsCatalog } from '../../playlists/playlist-items-catalog';
import { PlaylistAppearance, PLAYLIST_NAME_LIMIT, playlistNameLength } from '../../playlists/playlist-transport';
import { IconComponent } from '../../shared/icon/icon.component';
import { EmptyStateComponent } from '../../shared/empty-state/empty-state.component';
import { PlaylistPickerComponent } from '../playlist-picker/playlist-picker.component';

@Component({
  selector: 'app-playlist-view',
  imports: [IconComponent, EmptyStateComponent, PlaylistPickerComponent],
  templateUrl: './playlist-view.component.html',
  styleUrl: './playlist-view.component.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PlaylistViewComponent {
  private readonly catalog = inject(PlaylistCatalog);
  private readonly itemsCatalog = inject(PlaylistItemsCatalog);
  private readonly navigation = inject(NavigationService);

  readonly playlistId = input.required<number>();

  protected readonly playlist = computed(() => this.catalog.byId(this.playlistId()) ?? null);
  protected readonly items = this.itemsCatalog.items;
  protected readonly itemsError = this.itemsCatalog.error;
  protected readonly itemsLoading = this.itemsCatalog.loading;
  protected readonly renaming = signal(false);
  protected readonly draft = signal('');
  protected readonly confirming = signal(false);
  protected readonly picking = signal(false);
  protected readonly formError = signal<string | null>(null);
  protected readonly catalogError = this.catalog.error;
  protected readonly busy = computed(() => this.catalog.busy() || this.itemsCatalog.busy());
  protected readonly draggingId = signal<number | null>(null);
  protected readonly dropIndex = signal<number | null>(null);

  constructor() {
    effect(() => {
      const id = this.playlistId();
      this.picking.set(false);
      this.draggingId.set(null);
      this.dropIndex.set(null);
      this.itemsCatalog.show(id);
    });
  }

  protected libraryLabel(): string {
    const library = this.playlist()?.library;
    return library === null || library === undefined ? 'Sin biblioteca' : libraryName(library);
  }

  protected libraryInfo() {
    const library = this.playlist()?.library;
    return LIBRARIES.find((entry) => entry.id === library) ?? null;
  }

  protected shownTitle(item: PlaylistAppearance): string {
    return displayTitle(item.title);
  }

  protected appearanceLabel(item: PlaylistAppearance, index: number): string {
    return `${this.shownTitle(item)}, aparición ${index + 1}`;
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

  protected startPick(): void {
    if (this.playlist()?.library === null || this.busy()) {
      return;
    }
    this.picking.set(true);
  }

  protected closePick(): void {
    this.picking.set(false);
  }

  protected async removeAppearance(appearanceId: number): Promise<void> {
    if (this.busy() || this.playlist()?.library === null) {
      return;
    }
    await this.itemsCatalog.remove(this.playlistId(), appearanceId);
  }

  protected async move(appearanceId: number, delta: number): Promise<void> {
    if (this.busy() || this.playlist()?.library === null) {
      return;
    }
    const ids = this.itemsCatalog.appearanceIds();
    const from = ids.indexOf(appearanceId);
    const to = from + delta;
    if (from < 0 || to < 0 || to >= ids.length) {
      return;
    }
    const next = [...ids];
    const [moved] = next.splice(from, 1);
    next.splice(to, 0, moved);
    await this.itemsCatalog.reorder(this.playlistId(), next);
  }

  protected onGripPointerDown(event: PointerEvent, appearanceId: number): void {
    if (this.busy() || this.playlist()?.library === null || event.button !== 0) {
      return;
    }
    event.preventDefault();
    const grip = event.currentTarget;
    if (grip instanceof HTMLElement && typeof grip.setPointerCapture === 'function') {
      grip.setPointerCapture(event.pointerId);
    }
    this.draggingId.set(appearanceId);
    this.dropIndex.set(this.itemsCatalog.appearanceIds().indexOf(appearanceId));
  }

  @HostListener('document:pointermove', ['$event'])
  protected onPointerMove(event: PointerEvent): void {
    if (this.draggingId() === null) {
      return;
    }
    this.dropIndex.set(this.indexFromPoint(event.clientX, event.clientY));
  }

  @HostListener('document:pointerup', ['$event'])
  protected async onPointerUp(event: PointerEvent): Promise<void> {
    const appearanceId = this.draggingId();
    const index = this.indexFromPoint(event.clientX, event.clientY);
    this.draggingId.set(null);
    this.dropIndex.set(null);
    if (appearanceId === null || index === null || this.busy() || this.playlist()?.library === null) {
      return;
    }
    const ids = this.itemsCatalog.appearanceIds();
    const from = ids.indexOf(appearanceId);
    if (from < 0) {
      return;
    }
    const next = [...ids];
    const [moved] = next.splice(from, 1);
    const target = Math.min(index, next.length);
    next.splice(target, 0, moved);
    if (next.every((id, position) => id === ids[position])) {
      return;
    }
    await this.itemsCatalog.reorder(this.playlistId(), next);
  }

  private indexFromPoint(x: number, y: number): number | null {
    if (typeof document.elementFromPoint !== 'function') {
      return null;
    }
    const node = document.elementFromPoint(x, y);
    if (!(node instanceof Element)) {
      return null;
    }
    if (node.closest('.drop-end') !== null) {
      return this.items().length;
    }
    const row = node.closest('[data-appearance-id]');
    if (!(row instanceof HTMLElement)) {
      return null;
    }
    const appearanceId = Number(row.dataset['appearanceId']);
    const index = this.itemsCatalog.appearanceIds().indexOf(appearanceId);
    return index < 0 ? null : index;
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
