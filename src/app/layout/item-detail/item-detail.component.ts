import {
  ChangeDetectionStrategy,
  Component,
  DestroyRef,
  effect,
  inject,
  input,
  output,
  signal,
  untracked,
} from '@angular/core';
import { coverUrl, displayTitle, formatDuration } from '../../library/library-card';
import {
  FileRecordStatus,
  ImportedFields,
  ItemUpdateRequest,
  LibraryDetail,
  LibraryTransport,
} from '../../library/library-transport';
import { Library, Section } from '../../navigation/navigation';
import { NavigationService } from '../../navigation/navigation.service';
import { describeError } from '../../shared/describe-error';
import { IconComponent } from '../../shared/icon/icon.component';

interface Draft {
  title: string;
  artist: string;
  album: string;
  genre: string;
  year: number | null;
}

type LeavePrompt = 'close' | 'section';

@Component({
  selector: 'app-item-detail',
  imports: [IconComponent],
  templateUrl: './item-detail.component.html',
  styleUrl: './item-detail.component.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ItemDetailComponent {
  private readonly transport = inject(LibraryTransport);
  private readonly navigation = inject(NavigationService);
  private readonly destroyRef = inject(DestroyRef);
  private alive = true;
  private seenId: number | null = null;
  private requestToken = 0;

  readonly phase = input.required<'idle' | 'loading' | 'ready' | 'error'>();
  readonly item = input<LibraryDetail | null>(null);
  readonly error = input<string | null>(null);
  readonly library = input.required<Library>();
  readonly favoritePending = input(false);

  readonly closed = output<void>();
  readonly retry = output<void>();
  readonly favoriteToggle = output<void>();
  readonly saved = output<LibraryDetail>();
  readonly reconciled = output<LibraryDetail>();

  protected readonly editing = signal(false);
  protected readonly saving = signal(false);
  protected readonly prompt = signal<LeavePrompt | null>(null);
  protected readonly saveError = signal<string | null>(null);
  protected readonly title = signal('');
  protected readonly artist = signal('');
  protected readonly album = signal('');
  protected readonly genre = signal('');
  protected readonly year = signal('');
  private readonly baseline = signal<Draft | null>(null);
  private readonly importedFields = signal<ImportedFields>({});
  private readonly coverFailed = signal(false);
  private pendingSection: Section | null = null;

  constructor() {
    this.destroyRef.onDestroy(() => {
      this.alive = false;
    });
    effect(() => {
      const id = this.item()?.id ?? null;
      if (id !== this.seenId) {
        this.seenId = id;
        untracked(() => {
          this.coverFailed.set(false);
          this.stopEditing();
        });
      }
    });
  }

  blockSection(next: Section): boolean {
    if (this.saving()) {
      return true;
    }
    if (!this.hasPendingChanges()) {
      return false;
    }
    this.pendingSection = next;
    this.prompt.set('section');
    return true;
  }

  interceptEscape(event: Event): boolean {
    if (this.prompt() !== null) {
      event.preventDefault();
      this.keepEditing();
      return true;
    }
    if (this.saving()) {
      event.preventDefault();
      return true;
    }
    if (this.hasPendingChanges()) {
      event.preventDefault();
      this.pendingSection = null;
      this.prompt.set('close');
      return true;
    }
    return false;
  }

  protected back(): void {
    if (this.saving()) {
      return;
    }
    if (this.prompt() !== null) {
      return;
    }
    if (this.hasPendingChanges()) {
      this.pendingSection = null;
      this.prompt.set('close');
      return;
    }
    this.closed.emit();
  }

  protected edit(): void {
    const item = this.item();
    if (item === null || this.saving()) {
      return;
    }
    this.title.set(item.title);
    this.artist.set(item.artist);
    this.album.set(item.album);
    this.genre.set(item.genre);
    this.year.set(item.year === null ? '' : String(item.year));
    this.baseline.set(this.draftOf(item));
    this.importedFields.set(item.imported);
    this.saveError.set(null);
    this.editing.set(true);
  }

  protected cancelEdit(): void {
    if (this.saving() || this.prompt() !== null) {
      return;
    }
    this.stopEditing();
  }

  protected keepEditing(): void {
    this.prompt.set(null);
    this.pendingSection = null;
  }

  protected discardAndContinue(): void {
    if (this.saving()) {
      return;
    }
    const section = this.pendingSection;
    const closing = this.prompt() === 'close';
    this.pendingSection = null;
    this.prompt.set(null);
    this.stopEditing();
    if (section !== null) {
      this.navigation.select(section);
    }
    if (closing) {
      this.closed.emit();
    }
  }

  protected restore(field: 'title' | 'artist' | 'album' | 'genre' | 'year'): void {
    if (this.saving() || this.prompt() !== null || !this.canRestore(field)) {
      return;
    }
    const imported = this.importedFields();
    if (field === 'year') {
      this.year.set(imported.year == null ? '' : String(imported.year));
      return;
    }
    const value = imported[field];
    if (value === undefined) {
      return;
    }
    this.field(field).set(value);
  }

  protected canRestore(field: 'title' | 'artist' | 'album' | 'genre' | 'year'): boolean {
    return Object.prototype.hasOwnProperty.call(this.importedFields(), field);
  }

  protected dirty(): boolean {
    const base = this.baseline();
    if (!this.editing() || base === null) {
      return false;
    }
    const year = this.parsedYear();
    return (
      this.title().trim() !== base.title ||
      this.artist().trim() !== base.artist ||
      this.album().trim() !== base.album ||
      this.genre().trim() !== base.genre ||
      year !== base.year
    );
  }

  protected save(): void {
    if (this.saving() || this.prompt() !== null || !this.dirty()) {
      return;
    }
    const item = this.item();
    const base = this.baseline();
    if (item === null || base === null) {
      return;
    }
    const year = this.parsedYear();
    if (year === 'invalid') {
      this.saveError.set('El año tiene que estar entre 1000 y 9999.');
      return;
    }
    const request: ItemUpdateRequest = {
      id: item.id,
      library: this.library().id,
      title: this.title().trim(),
      artist: this.artist().trim(),
      album: this.album().trim(),
      genre: this.genre().trim(),
      year,
      baseTitle: base.title,
      baseArtist: base.artist,
      baseAlbum: base.album,
      baseGenre: base.genre,
      baseYear: base.year,
    };
    this.requestToken += 1;
    const token = this.requestToken;
    this.saving.set(true);
    this.saveError.set(null);
    void this.transport.updateItem(request).then(
      (result) => {
        if (!this.alive || token !== this.requestToken || this.item()?.id !== item.id) {
          return;
        }
        this.saving.set(false);
        if (result.kind === 'conflict') {
          this.baseline.set(this.draftOf(result.detail));
          this.importedFields.set(result.detail.imported);
          this.saveError.set('Los datos de la ficha cambiaron. No se han guardado tus cambios.');
          this.reconciled.emit(result.detail);
          return;
        }
        this.stopEditing();
        this.saved.emit(result.detail);
      },
      (error: unknown) => {
        if (!this.alive || token !== this.requestToken) {
          return;
        }
        this.saving.set(false);
        this.saveError.set(describeError(error));
      },
    );
  }

  protected read(event: Event): string {
    const target = event.target;
    return target instanceof HTMLInputElement ? target.value : '';
  }

  protected shownTitle(item: LibraryDetail): string {
    return displayTitle(item.title);
  }

  protected shownDuration(item: LibraryDetail): string | null {
    return formatDuration(item.durationMs);
  }

  protected image(): string | null {
    const item = this.item();
    if (item === null || this.coverFailed()) {
      return null;
    }
    return coverUrl(item.cover);
  }

  protected coverFailedNow(): void {
    this.coverFailed.set(true);
  }

  protected fileStatusText(status: FileRecordStatus): string {
    switch (status) {
      case 'available':
        return 'Disponible según el registro. No se ha comprobado el disco al abrir la ficha.';
      case 'missing':
        return 'Marcado como no disponible. La ficha se conserva.';
      case 'unknown':
        return 'Estado no comprobado: el registro no tiene información del archivo principal.';
    }
  }

  private hasPendingChanges(): boolean {
    return this.editing() && this.dirty();
  }

  private parsedYear(): number | null | 'invalid' {
    const text = this.year().trim();
    if (text === '') {
      return null;
    }
    if (!/^\d{4}$/.test(text)) {
      return 'invalid';
    }
    const value = Number(text);
    return value >= 1000 && value <= 9999 ? value : 'invalid';
  }

  private draftOf(item: LibraryDetail): Draft {
    return {
      title: item.title,
      artist: item.artist,
      album: item.album,
      genre: item.genre,
      year: item.year,
    };
  }

  private field(name: 'title' | 'artist' | 'album' | 'genre') {
    switch (name) {
      case 'title':
        return this.title;
      case 'artist':
        return this.artist;
      case 'album':
        return this.album;
      case 'genre':
        return this.genre;
    }
  }

  private stopEditing(): void {
    this.editing.set(false);
    this.prompt.set(null);
    this.pendingSection = null;
    this.baseline.set(null);
    this.saveError.set(null);
    this.requestToken += 1;
    this.saving.set(false);
  }
}
