import { Injectable, inject, signal } from '@angular/core';
import { LibraryId } from '../navigation/navigation';
import { describeError } from '../shared/describe-error';
import { LibraryCard, LibraryCursor, LibraryTransport } from './library-transport';

@Injectable({ providedIn: 'root' })
export class LibraryCatalog {
  private readonly transport = inject(LibraryTransport);
  private generation = 0;
  private flight: string | null = null;
  private libraryId: LibraryId | null = null;
  private revision = -1;
  private query = '';
  private favoritesOnly = false;
  private hasMore = false;
  private readonly pending = new Set<number>();
  private readonly overlays = new Map<number, boolean>();

  readonly cards = signal<LibraryCard[]>([]);
  readonly loading = signal(false);
  readonly updating = signal(false);
  readonly hasQuery = signal(false);
  readonly hasFavorites = signal(false);
  readonly pendingFavorites = signal<ReadonlySet<number>>(new Set());
  readonly error = signal<string | null>(null);
  readonly favoriteError = signal<string | null>(null);

  show(library: LibraryId, revision: number, query = '', favoritesOnly = false): void {
    const normalized = query.trim();
    if (
      this.libraryId === library &&
      this.revision === revision &&
      this.query === normalized &&
      this.favoritesOnly === favoritesOnly
    ) {
      return;
    }
    const sameLibrary = this.libraryId === library;
    const queryChanged = this.query !== normalized;
    const favoritesChanged = this.favoritesOnly !== favoritesOnly;
    const revisionChanged = this.revision !== revision;
    this.libraryId = library;
    this.revision = revision;
    this.query = normalized;
    this.favoritesOnly = favoritesOnly;
    this.generation += 1;
    this.flight = null;
    this.hasMore = false;
    this.pending.clear();
    this.overlays.clear();
    this.pendingFavorites.set(new Set());
    this.cards.set([]);
    this.error.set(null);
    this.favoriteError.set(null);
    this.hasQuery.set(normalized !== '');
    this.hasFavorites.set(favoritesOnly);
    this.updating.set(
      sameLibrary &&
        (queryChanged || favoritesChanged || (revisionChanged && (normalized !== '' || favoritesOnly))),
    );
    this.loading.set(true);
    void this.request(this.generation, library, normalized, favoritesOnly, null, false);
  }

  setFavorite(id: number, favorite: boolean): Promise<'saved' | 'failed' | 'stale' | 'ignored'> {
    if (this.pending.has(id) || this.libraryId === null) {
      return Promise.resolve('ignored');
    }
    const current = this.cards().find((card) => card.id === id);
    if (current !== undefined && current.favorite === favorite) {
      return Promise.resolve('ignored');
    }
    const previous = current?.favorite ?? !favorite;
    const library = this.libraryId;
    const generation = this.generation;
    this.pending.add(id);
    this.pendingFavorites.set(new Set(this.pending));
    this.favoriteError.set(null);
    this.cards.update((cards) => cards.map((card) => (card.id === id ? { ...card, favorite } : card)));
    return this.finishFavorite(generation, library, id, favorite, previous);
  }

  continue(): void {
    const library = this.libraryId;
    const last = this.cards().at(-1);
    if (library === null || !this.hasMore || this.loading() || this.error() !== null || last === undefined) {
      return;
    }
    void this.request(
      this.generation,
      library,
      this.query,
      this.favoritesOnly,
      { title: last.title, id: last.id },
      true,
    );
  }

  reloadListed(): void {
    this.reload();
  }

  replaceCover(id: number, cover: string | null): void {
    this.cards.update((cards) => cards.map((card) => (card.id === id ? { ...card, cover } : card)));
  }

  retry(): void {
    const library = this.libraryId;
    if (library === null || this.loading()) {
      return;
    }
    const last = this.cards().at(-1);
    this.error.set(null);
    this.loading.set(true);
    void this.request(
      this.generation,
      library,
      this.query,
      this.favoritesOnly,
      last === undefined ? null : { title: last.title, id: last.id },
      last !== undefined,
    );
  }

  private async finishFavorite(
    generation: number,
    library: LibraryId,
    id: number,
    favorite: boolean,
    previous: boolean,
  ): Promise<'saved' | 'failed' | 'stale'> {
    try {
      const saved = await this.transport.setFavorite({ id, library, favorite });
      if (generation !== this.generation || this.libraryId !== library) {
        return 'stale';
      }
      if (this.favoritesOnly) {
        this.reload();
        return 'saved';
      }
      this.overlays.set(id, saved);
      this.cards.update((cards) => cards.map((card) => (card.id === id ? { ...card, favorite: saved } : card)));
      return 'saved';
    } catch {
      if (generation !== this.generation || this.libraryId !== library) {
        return 'stale';
      }
      this.cards.update((cards) => cards.map((card) => (card.id === id ? { ...card, favorite: previous } : card)));
      this.favoriteError.set('No se ha podido guardar el favorito.');
      return 'failed';
    } finally {
      if (this.pending.delete(id)) {
        this.pendingFavorites.set(new Set(this.pending));
      }
    }
  }

  private reload(): void {
    const library = this.libraryId;
    if (library === null) {
      return;
    }
    this.generation += 1;
    this.flight = null;
    this.hasMore = false;
    this.overlays.clear();
    this.cards.set([]);
    this.error.set(null);
    this.updating.set(true);
    this.loading.set(true);
    void this.request(this.generation, library, this.query, this.favoritesOnly, null, false);
  }

  private async request(
    generation: number,
    library: LibraryId,
    query: string,
    favoritesOnly: boolean,
    cursor: LibraryCursor | null,
    append: boolean,
  ): Promise<void> {
    const key = `${generation}:${query}:${favoritesOnly ? 'favorites' : 'all'}:${cursor === null ? 'first' : `${cursor.id}\u0000${cursor.title}`}`;
    if (this.flight === key) {
      return;
    }
    this.flight = key;
    this.loading.set(true);
    try {
      const page = await this.transport.list({ library, query, favoritesOnly, cursor });
      if (generation !== this.generation) {
        return;
      }
      const items = page.items.map((item) =>
        this.overlays.has(item.id) ? { ...item, favorite: this.overlays.get(item.id)! } : item,
      );
      this.cards.set(append ? [...this.cards(), ...items] : items);
      this.hasMore = page.hasMore && page.items.length > 0;
      this.error.set(null);
    } catch (error) {
      if (generation !== this.generation) {
        return;
      }
      this.hasMore = false;
      this.error.set(describeError(error));
    } finally {
      if (this.flight === key) {
        this.flight = null;
      }
      if (generation === this.generation) {
        this.loading.set(false);
        this.updating.set(false);
      }
    }
  }
}
