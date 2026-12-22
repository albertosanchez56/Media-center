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
import { FileDialog } from '../../import/file-dialog';
import { coverUrl, displayTitle, formatDuration } from '../../library/library-card';
import {
  CoverChangeRequest,
  CoverUpdateResult,
  DESCRIPTION_LIMIT,
  FileRecordStatus,
  ImportedFields,
  ItemUpdateRequest,
  LibraryDetail,
  LibraryTransport,
  descriptionLength,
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
  description: string;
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
  private readonly dialogs = inject(FileDialog);
  private readonly navigation = inject(NavigationService);
  private readonly destroyRef = inject(DestroyRef);
  private alive = true;
  private seenId: number | null = null;
  private seenCover: string | null = null;
  private requestToken = 0;
  private coverToken = 0;

  readonly phase = input.required<'idle' | 'loading' | 'ready' | 'error'>();
  readonly item = input<LibraryDetail | null>(null);
  readonly error = input<string | null>(null);
  readonly library = input.required<Library>();
  readonly favoritePending = input(false);

  readonly closed = output<void>();
  readonly paneContinued = output<void>();
  readonly retry = output<void>();
  readonly favoriteToggle = output<void>();
  readonly saved = output<LibraryDetail>();
  readonly reconciled = output<LibraryDetail>();
  readonly coverChanged = output<LibraryDetail>();

  protected readonly editing = signal(false);
  protected readonly saving = signal(false);
  protected readonly coverBusy = signal(false);
  protected readonly prompt = signal<LeavePrompt | null>(null);
  protected readonly saveError = signal<string | null>(null);
  protected readonly coverError = signal<string | null>(null);
  protected readonly title = signal('');
  protected readonly artist = signal('');
  protected readonly album = signal('');
  protected readonly genre = signal('');
  protected readonly year = signal('');
  protected readonly description = signal('');
  private readonly baseline = signal<Draft | null>(null);
  private readonly importedFields = signal<ImportedFields>({});
  private readonly coverFailed = signal(false);
  private pendingSection: Section | null = null;
  private pendingPane = false;

  constructor() {
    this.destroyRef.onDestroy(() => {
      this.alive = false;
    });
    effect(() => {
      const current = this.item();
      const id = current?.id ?? null;
      const cover = current?.cover ?? null;
      if (id !== this.seenId) {
        this.seenId = id;
        this.seenCover = cover;
        untracked(() => {
          this.coverFailed.set(false);
          this.stopEditing();
        });
      } else if (cover !== this.seenCover) {
        this.seenCover = cover;
        untracked(() => {
          this.coverFailed.set(false);
        });
      }
    });
  }

  blockSection(next: Section): boolean {
    if (this.saving() || this.coverBusy()) {
      return true;
    }
    if (!this.hasPendingChanges()) {
      return false;
    }
    this.pendingSection = next;
    this.prompt.set('section');
    return true;
  }

  blockPane(): boolean {
    if (this.saving() || this.coverBusy()) {
      return true;
    }
    if (!this.hasPendingChanges()) {
      return false;
    }
    this.pendingSection = null;
    this.pendingPane = true;
    this.prompt.set('close');
    return true;
  }

  interceptEscape(event: Event): boolean {
    if (this.prompt() !== null) {
      event.preventDefault();
      this.keepEditing();
      return true;
    }
    if (this.saving() || this.coverBusy()) {
      event.preventDefault();
      return true;
    }
    if (this.hasPendingChanges()) {
      event.preventDefault();
      this.pendingSection = null;
      this.pendingPane = false;
      this.prompt.set('close');
      return true;
    }
    return false;
  }

  protected back(): void {
    if (this.saving() || this.coverBusy()) {
      return;
    }
    if (this.prompt() !== null) {
      return;
    }
    if (this.hasPendingChanges()) {
      this.pendingSection = null;
      this.pendingPane = false;
      this.prompt.set('close');
      return;
    }
    this.closed.emit();
  }

  protected edit(): void {
    const item = this.item();
    if (item === null || this.saving() || this.coverBusy()) {
      return;
    }
    this.title.set(item.title);
    this.artist.set(item.artist);
    this.album.set(item.album);
    this.genre.set(item.genre);
    this.year.set(item.year === null ? '' : String(item.year));
    this.description.set(item.description);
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
    this.pendingPane = false;
  }

  protected discardAndContinue(): void {
    if (this.saving()) {
      return;
    }
    const section = this.pendingSection;
    const closing = this.prompt() === 'close' && !this.pendingPane;
    const pane = this.pendingPane;
    this.pendingSection = null;
    this.pendingPane = false;
    this.prompt.set(null);
    this.stopEditing();
    if (section !== null) {
      this.navigation.select(section);
    }
    if (closing) {
      this.closed.emit();
    }
    if (pane) {
      this.paneContinued.emit();
    }
  }

  protected restore(field: 'title' | 'artist' | 'album' | 'genre' | 'year' | 'description'): void {
    if (this.saving() || this.prompt() !== null || !this.canRestore(field)) {
      return;
    }
    const imported = this.importedFields();
    if (field === 'year') {
      this.year.set(imported.year == null ? '' : String(imported.year));
      return;
    }
    if (field === 'description') {
      if (imported.description === undefined) {
        return;
      }
      this.description.set(imported.description);
      return;
    }
    const value = imported[field];
    if (value === undefined) {
      return;
    }
    this.field(field).set(value);
  }

  protected canRestore(field: 'title' | 'artist' | 'album' | 'genre' | 'year' | 'description'): boolean {
    return Object.prototype.hasOwnProperty.call(this.importedFields(), field);
  }

  protected editsDescription(): boolean {
    const id = this.library().id;
    return id === 'video' || id === 'movie';
  }

  protected canRestoreCover(item: LibraryDetail): boolean {
    return item.hasEmbeddedCover && item.selectedCoverSource !== null && item.selectedCoverSource !== 'embedded';
  }

  protected chooseCover(): void {
    const item = this.item();
    if (item === null || this.editing() || this.coverBusy() || this.saving()) {
      return;
    }
    void this.dialogs.openImage().then(
      (path) => {
        const current = this.item();
        if (!this.alive || path === null || current === null || current.id !== item.id || this.editing()) {
          return;
        }
        this.applyCover(
          this.transport.setCover({
            id: current.id,
            library: this.library().id,
            path,
            baseCover: current.cover,
            baseCoverSource: current.selectedCoverSource,
          }),
          current.id,
        );
      },
      (error: unknown) => {
        if (!this.alive || this.editing()) {
          return;
        }
        this.coverError.set(describeError(error));
      },
    );
  }

  protected restoreCover(): void {
    const item = this.item();
    if (item === null || this.editing() || this.coverBusy() || this.saving() || !this.canRestoreCover(item)) {
      return;
    }
    const request: CoverChangeRequest = {
      id: item.id,
      library: this.library().id,
      baseCover: item.cover,
      baseCoverSource: item.selectedCoverSource,
    };
    this.applyCover(this.transport.restoreCover(request), item.id);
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
      year !== base.year ||
      (this.editsDescription() && this.description().trim() !== base.description)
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
    const description = this.editsDescription() ? this.description().trim() : base.description;
    if (this.editsDescription() && descriptionLength(description) > DESCRIPTION_LIMIT) {
      this.saveError.set('La descripción es demasiado larga.');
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
      description,
      baseDescription: base.description,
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
    return target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement ? target.value : '';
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
      description: item.description,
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

  private applyCover(pending: Promise<CoverUpdateResult>, id: number): void {
    this.coverToken += 1;
    const token = this.coverToken;
    this.coverBusy.set(true);
    this.coverError.set(null);
    void pending.then(
      (result) => {
        if (!this.alive || token !== this.coverToken) {
          return;
        }
        this.coverBusy.set(false);
        if (this.item()?.id !== id) {
          return;
        }
        if (result.kind === 'conflict') {
          this.coverError.set('La portada de la ficha cambió. No se ha guardado la imagen.');
        }
        this.coverChanged.emit(result.detail);
      },
      (error: unknown) => {
        if (!this.alive || token !== this.coverToken) {
          return;
        }
        this.coverBusy.set(false);
        if (this.item()?.id !== id) {
          return;
        }
        this.coverError.set(describeError(error));
      },
    );
  }

  private stopEditing(): void {
    this.editing.set(false);
    this.prompt.set(null);
    this.pendingSection = null;
    this.pendingPane = false;
    this.baseline.set(null);
    this.saveError.set(null);
    this.requestToken += 1;
    this.saving.set(false);
  }
}
