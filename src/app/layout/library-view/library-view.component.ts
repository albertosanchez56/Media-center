import {
  ChangeDetectionStrategy,
  Component,
  DestroyRef,
  ElementRef,
  HostListener,
  Injector,
  afterNextRender,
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
import { LibraryCard, LibraryDetail, LibraryTransport } from '../../library/library-transport';
import { ItemDetailComponent } from '../item-detail/item-detail.component';
import { Library, LibraryId } from '../../navigation/navigation';
import { NavigationService } from '../../navigation/navigation.service';
import { PlaylistCatalog } from '../../playlists/playlist-catalog';
import { PlaylistItemsCatalog } from '../../playlists/playlist-items-catalog';
import { CollectionCatalog } from '../../collections/collection-catalog';
import { CollectionItemsCatalog } from '../../collections/collection-items-catalog';
import { CollectionCard } from '../../collections/collection-transport';
import { describeError } from '../../shared/describe-error';
import { EmptyStateComponent } from '../../shared/empty-state/empty-state.component';
import { IconComponent } from '../../shared/icon/icon.component';
import { LibraryCollectionsComponent } from '../library-collections/library-collections.component';
import { CollectionViewComponent } from '../collection-view/collection-view.component';

@Component({
  selector: 'app-library-view',
  imports: [
    IconComponent,
    EmptyStateComponent,
    ImportPanelComponent,
    ItemDetailComponent,
    LibraryCollectionsComponent,
    CollectionViewComponent,
  ],
  templateUrl: './library-view.component.html',
  styleUrl: './library-view.component.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class LibraryViewComponent {
  private readonly session = inject(ImportSession);
  private readonly destroyRef = inject(DestroyRef);
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly injector = inject(Injector);
  private readonly transport = inject(LibraryTransport);
  private readonly navigation = inject(NavigationService);
  private readonly sentinel = viewChild<ElementRef<HTMLElement>>('sentinel');
  private readonly detailView = viewChild(ItemDetailComponent);
  private observer: IntersectionObserver | null = null;
  private sentinelVisible = false;
  private wasLoading = false;
  private seenLibrary: LibraryId | null = null;
  private searchTimer: ReturnType<typeof setTimeout> | null = null;
  private detailToken = 0;
  private scrollOffset = 0;
  private libraryScroll = 0;
  private openedFromId: number | null = null;
  private pendingPane: 'library' | 'collections' | null = null;

  protected readonly catalog = inject(LibraryCatalog);
  private readonly playlists = inject(PlaylistCatalog);
  private readonly playlistItems = inject(PlaylistItemsCatalog);
  private readonly collections = inject(CollectionCatalog);
  private readonly collectionItems = inject(CollectionItemsCatalog);
  protected readonly view = signal<'grid' | 'list'>('grid');
  protected readonly query = signal('');
  protected readonly favoritesOnly = signal(false);
  private readonly committed = signal('');
  protected readonly failedCovers = signal<ReadonlySet<number>>(new Set());
  protected readonly detailOpen = signal(false);
  protected readonly detailPhase = signal<'idle' | 'loading' | 'ready' | 'error'>('idle');
  protected readonly detailItem = signal<LibraryDetail | null>(null);
  protected readonly detailError = signal<string | null>(null);
  protected readonly selecting = signal(false);
  protected readonly selectKind = signal<'playlist' | 'collection'>('playlist');
  protected readonly selectedIds = signal<number[]>([]);
  protected readonly destinationId = signal<number | null>(null);
  protected readonly addError = signal<string | null>(null);
  protected readonly adding = this.playlistItems.busy;
  protected readonly addingToCollection = this.collectionItems.busy;
  protected readonly pane = signal<'library' | 'collections'>('library');
  protected readonly openCollectionId = signal<number | null>(null);

  readonly library = input.required<Library>();

  constructor() {
    this.navigation.setLeaveGuard((next) => this.detailView()?.blockSection(next) ?? false);
    effect(() => {
      const library = this.library().id;
      const revision = this.session.libraryRevision();
      const typed = this.committed();
      const favorites = this.favoritesOnly();
      const libraryChanged = this.seenLibrary !== library;
      if (libraryChanged) {
        this.seenLibrary = library;
        untracked(() => {
          this.cancelSelect();
          this.dismissDetail(false);
          this.pane.set('library');
          this.openCollectionId.set(null);
          this.libraryScroll = 0;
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
      const paused = this.detailOpen();
      untracked(() => {
        if (paused) {
          this.observer?.disconnect();
          this.observer = null;
          return;
        }
        this.observe(element);
      });
    });

    effect(() => {
      if (!this.selecting()) {
        return;
      }
      const destinations =
        this.selectKind() === 'collection' ? this.libraryCollections() : this.libraryPlaylists();
      untracked(() => {
        const current = this.destinationId();
        if (current === null || !destinations.some((entry) => entry.id === current)) {
          this.destinationId.set(destinations[0]?.id ?? null);
        }
      });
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
      this.navigation.setLeaveGuard(null);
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
    void this.catalog.setFavorite(card.id, !card.favorite);
  }

  protected libraryPlaylists() {
    return this.playlists.playlists().filter((playlist) => playlist.library === this.library().id);
  }

  protected libraryCollections() {
    return this.collections.collections().filter((collection) => collection.library === this.library().id);
  }

  protected showPane(pane: 'library' | 'collections'): void {
    if (this.detailOpen() && this.detailView()?.blockPane()) {
      this.pendingPane = pane;
      return;
    }
    this.pendingPane = null;
    this.cancelSelect();
    if (this.pane() === 'library') {
      this.libraryScroll = this.detailOpen()
        ? this.scrollOffset
        : (this.scrollParent()?.scrollTop ?? 0);
    }
    if (this.detailOpen()) {
      this.closeDetail();
    }
    this.openCollectionId.set(null);
    this.pane.set(pane);
    if (pane === 'collections') {
      this.collections.show(this.library().id);
      return;
    }
    const offset = this.libraryScroll;
    afterNextRender(
      () => {
        const scroller = this.scrollParent();
        if (scroller !== null) {
          scroller.scrollTop = offset;
        }
      },
      { injector: this.injector },
    );
  }

  protected openCollection(id: number): void {
    this.openCollectionId.set(id);
  }

  protected closeCollection(): void {
    this.openCollectionId.set(null);
    this.collections.show(this.library().id);
  }

  protected openCollectionCard(card: CollectionCard): void {
    this.openDetail({
      id: card.id,
      title: card.title,
      artist: card.artist,
      album: card.album,
      durationMs: card.durationMs,
      favorite: card.favorite,
      cover: card.cover,
    });
  }

  protected startSelect(): void {
    this.playlists.load();
    this.selectKind.set('playlist');
    this.selecting.set(true);
    this.selectedIds.set([]);
    this.destinationId.set(this.libraryPlaylists()[0]?.id ?? null);
    this.addError.set(null);
  }

  protected startSelectCollection(): void {
    this.collections.show(this.library().id);
    this.selectKind.set('collection');
    this.selecting.set(true);
    this.selectedIds.set([]);
    this.destinationId.set(this.libraryCollections()[0]?.id ?? null);
    this.addError.set(null);
  }

  protected cancelSelect(): void {
    this.selecting.set(false);
    this.selectedIds.set([]);
    this.destinationId.set(null);
    this.addError.set(null);
  }

  protected isSelected(id: number): boolean {
    return this.selectedIds().includes(id);
  }

  protected onCardActivate(card: LibraryCard): void {
    if (this.selecting()) {
      this.selectedIds.update((ids) =>
        ids.includes(card.id) ? ids.filter((id) => id !== card.id) : [...ids, card.id],
      );
      return;
    }
    this.openDetail(card);
  }

  protected onDestination(event: Event): void {
    const target = event.target;
    const value = target instanceof HTMLSelectElement ? Number(target.value) : NaN;
    this.destinationId.set(Number.isFinite(value) ? value : null);
  }

  protected async confirmAdd(): Promise<void> {
    const destinationId = this.destinationId();
    const ids = this.selectedIds();
    if (destinationId === null || ids.length === 0 || this.adding() || this.addingToCollection()) {
      return;
    }
    if (this.selectKind() === 'collection') {
      const collection = this.libraryCollections().find((entry) => entry.id === destinationId);
      if (collection === undefined) {
        this.addError.set('Elige una colección de esta biblioteca.');
        return;
      }
      const saved = await this.collectionItems.add(destinationId, ids);
      if (saved) {
        this.cancelSelect();
      } else {
        this.addError.set(this.collectionItems.error() ?? 'No se ha podido guardar la colección.');
      }
      return;
    }
    const playlist = this.libraryPlaylists().find((entry) => entry.id === destinationId);
    if (playlist === undefined) {
      this.addError.set('Elige una playlist de esta biblioteca.');
      return;
    }
    const saved = await this.playlistItems.add(destinationId, ids);
    if (saved) {
      this.cancelSelect();
    } else {
      this.addError.set(this.playlistItems.error() ?? 'No se ha podido guardar la playlist.');
    }
  }

  protected openDetail(card: LibraryCard): void {
    if (!this.detailOpen()) {
      this.scrollOffset = this.scrollParent()?.scrollTop ?? 0;
    }
    this.openedFromId = card.id;
    this.detailOpen.set(true);
    void this.requestDetail(card.id);
  }

  protected closeDetail(): void {
    this.pendingPane = null;
    this.dismissDetail(true);
  }

  protected continuePendingPane(): void {
    const pane = this.pendingPane;
    this.pendingPane = null;
    if (pane !== null) {
      this.showPane(pane);
    }
  }

  protected retryDetail(): void {
    const id = this.openedFromId;
    if (id === null) {
      return;
    }
    void this.requestDetail(id);
  }

  protected toggleDetailFavorite(): void {
    const item = this.detailItem();
    if (item === null || this.catalog.pendingFavorites().has(item.id)) {
      return;
    }
    const next = !item.favorite;
    const token = this.detailToken;
    const library = this.library().id;
    this.detailItem.set({ ...item, favorite: next });
    void this.catalog.setFavorite(item.id, next).then((outcome) => {
      if (token !== this.detailToken || this.library().id !== library) {
        return;
      }
      const current = this.detailItem();
      if (current === null || current.id !== item.id) {
        return;
      }
      if (outcome === 'failed') {
        this.detailItem.set({ ...current, favorite: item.favorite });
      } else if (outcome === 'saved') {
        this.detailItem.set({ ...current, favorite: next });
      }
    });
  }

  protected onDetailSaved(detail: LibraryDetail): void {
    const previous = this.detailItem();
    this.detailItem.set(this.keepPendingFavorite(detail));
    if (
      previous !== null &&
      (previous.title !== detail.title || previous.artist !== detail.artist || previous.album !== detail.album)
    ) {
      this.scrollOffset = 0;
      this.catalog.reloadListed();
    }
  }

  protected onDetailReconciled(detail: LibraryDetail): void {
    const current = this.detailItem();
    if (current === null || current.id !== detail.id) {
      return;
    }
    this.detailItem.set(this.keepPendingFavorite(detail));
  }

  protected onCoverChanged(detail: LibraryDetail): void {
    const current = this.detailItem();
    if (current === null || current.id !== detail.id) {
      return;
    }
    this.detailItem.set(this.keepPendingFavorite(detail));
    this.catalog.replaceCover(detail.id, detail.cover);
    this.failedCovers.update((failed) => {
      if (!failed.has(detail.id)) {
        return failed;
      }
      const next = new Set(failed);
      next.delete(detail.id);
      return next;
    });
  }

  @HostListener('document:keydown.escape', ['$event'])
  protected onEscape(event: Event): void {
    if (!this.detailOpen() || this.session.visible()) {
      return;
    }
    if (this.detailView()?.interceptEscape(event)) {
      return;
    }
    const target = event.target;
    if (
      target instanceof HTMLInputElement ||
      target instanceof HTMLTextAreaElement ||
      target instanceof HTMLSelectElement
    ) {
      return;
    }
    event.preventDefault();
    this.closeDetail();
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

  private requestDetail(id: number): void {
    const library = this.library().id;
    this.detailToken += 1;
    const token = this.detailToken;
    this.detailItem.set(null);
    this.detailError.set(null);
    this.detailPhase.set('loading');
    void this.transport.getItem({ id, library }).then(
      (item) => {
        if (token !== this.detailToken || this.library().id !== library || !this.detailOpen()) {
          return;
        }
        if (item.id !== id) {
          return;
        }
        this.detailItem.set(item);
        this.detailPhase.set('ready');
      },
      (error: unknown) => {
        if (token !== this.detailToken || this.library().id !== library || !this.detailOpen()) {
          return;
        }
        this.detailError.set(describeError(error));
        this.detailPhase.set('error');
      },
    );
  }

  private dismissDetail(restoreFocus: boolean): void {
    const wasOpen = this.detailOpen();
    this.detailToken += 1;
    this.detailOpen.set(false);
    this.detailItem.set(null);
    this.detailError.set(null);
    this.detailPhase.set('idle');
    if (!wasOpen || !restoreFocus) {
      if (!restoreFocus) {
        this.openedFromId = null;
      }
      return;
    }
    const id = this.openedFromId;
    const offset = this.scrollOffset;
    afterNextRender(
      () => {
        const scroller = this.scrollParent();
        if (scroller !== null) {
          scroller.scrollTop = offset;
        }
        if (id === null) {
          return;
        }
        const button = this.host.nativeElement.querySelector(`button.open-card[data-item-id="${id}"]`);
        if (button instanceof HTMLButtonElement) {
          button.focus();
        }
      },
      { injector: this.injector },
    );
  }

  private keepPendingFavorite(detail: LibraryDetail): LibraryDetail {
    const current = this.detailItem();
    if (current === null || current.id !== detail.id || !this.catalog.pendingFavorites().has(detail.id)) {
      return detail;
    }
    return { ...detail, favorite: current.favorite };
  }

  private scrollParent(): HTMLElement | null {
    let node = this.host.nativeElement.parentElement;
    while (node !== null) {
      const overflow = getComputedStyle(node).overflowY;
      if (overflow === 'auto' || overflow === 'scroll') {
        return node;
      }
      node = node.parentElement;
    }
    return null;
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
