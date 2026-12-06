import {
  ChangeDetectionStrategy,
  Component,
  DestroyRef,
  ElementRef,
  effect,
  inject,
  input,
  signal,
  untracked,
  viewChild,
} from '@angular/core';
import { ImportPanelComponent } from '../../import/import-panel.component';
import { ImportSession } from '../../import/import-session';
import { coverUrl, displayTitle, formatDuration } from '../../library/library-card';
import { LibraryCatalog } from '../../library/library-catalog';
import { LibraryCard } from '../../library/library-transport';
import { Library, LibraryId } from '../../navigation/navigation';
import { EmptyStateComponent } from '../../shared/empty-state/empty-state.component';
import { IconComponent } from '../../shared/icon/icon.component';

@Component({
  selector: 'app-library-view',
  imports: [IconComponent, EmptyStateComponent, ImportPanelComponent],
  templateUrl: './library-view.component.html',
  styleUrl: './library-view.component.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class LibraryViewComponent {
  private readonly session = inject(ImportSession);
  private readonly destroyRef = inject(DestroyRef);
  private readonly sentinel = viewChild<ElementRef<HTMLElement>>('sentinel');
  private observer: IntersectionObserver | null = null;
  private sentinelVisible = false;
  private wasLoading = false;
  private seenLibrary: LibraryId | null = null;
  private searchTimer: ReturnType<typeof setTimeout> | null = null;

  protected readonly catalog = inject(LibraryCatalog);
  protected readonly view = signal<'grid' | 'list'>('grid');
  protected readonly query = signal('');
  protected readonly favoritesOnly = signal(false);
  private readonly committed = signal('');
  protected readonly failedCovers = signal<ReadonlySet<number>>(new Set());

  readonly library = input.required<Library>();

  constructor() {
    effect(() => {
      const library = this.library().id;
      const revision = this.session.libraryRevision();
      const typed = this.committed();
      const favorites = this.favoritesOnly();
      const libraryChanged = this.seenLibrary !== library;
      if (libraryChanged) {
        this.seenLibrary = library;
        untracked(() => {
          this.failedCovers.set(new Set());
          this.sentinelVisible = false;
          this.query.set('');
          this.favoritesOnly.set(false);
          if (this.searchTimer !== null) {
            clearTimeout(this.searchTimer);
            this.searchTimer = null;
          }
          if (typed !== '') {
            this.committed.set('');
          }
        });
      }
      untracked(() =>
        this.catalog.show(library, revision, libraryChanged ? '' : typed, libraryChanged ? false : favorites),
      );
    });

    effect(() => {
      const element = this.sentinel()?.nativeElement;
      this.catalog.cards();
      untracked(() => this.observe(element));
    });

    effect(() => {
      const loading = this.catalog.loading();
      const finished = this.wasLoading && !loading;
      this.wasLoading = loading;
      if (finished && this.sentinelVisible && this.catalog.error() === null) {
        queueMicrotask(() => this.catalog.continue());
      }
    });

    this.destroyRef.onDestroy(() => {
      this.observer?.disconnect();
      if (this.searchTimer !== null) {
        clearTimeout(this.searchTimer);
      }
    });
  }

  protected searchValue(event: Event): string {
    const target = event.target;
    return target instanceof HTMLInputElement ? target.value : '';
  }

  protected toggleFavorites(): void {
    this.favoritesOnly.update((value) => !value);
  }

  protected toggleFavorite(card: LibraryCard): void {
    this.catalog.setFavorite(card.id, !card.favorite);
  }

  protected onSearch(value: string): void {
    this.query.set(value);
    if (this.searchTimer !== null) {
      clearTimeout(this.searchTimer);
    }
    this.searchTimer = setTimeout(() => {
      this.searchTimer = null;
      this.committed.set(value);
    }, 300);
  }

  protected openImport(): void {
    this.session.show(this.library().id);
  }

  protected retry(): void {
    this.catalog.retry();
  }

  protected shownTitle(card: LibraryCard): string {
    return displayTitle(card.title);
  }

  protected shownDuration(card: LibraryCard): string | null {
    return formatDuration(card.durationMs);
  }

  protected imageOf(card: LibraryCard): string | null {
    if (this.failedCovers().has(card.id)) {
      return null;
    }
    return coverUrl(card.cover);
  }

  protected coverFailed(id: number): void {
    this.failedCovers.update((current) => {
      const next = new Set(current);
      next.add(id);
      return next;
    });
  }

  private observe(element: HTMLElement | undefined): void {
    this.observer?.disconnect();
    this.observer = null;
    if (element === undefined || typeof IntersectionObserver === 'undefined') {
      return;
    }
    this.observer = new IntersectionObserver((entries) => {
      this.sentinelVisible = entries.some((entry) => entry.isIntersecting);
      if (this.sentinelVisible) {
        this.catalog.continue();
      }
    });
    this.observer.observe(element);
  }
}
