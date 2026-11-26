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
  private hasMore = false;

  readonly cards = signal<LibraryCard[]>([]);
  readonly loading = signal(false);
  readonly error = signal<string | null>(null);

  show(library: LibraryId, revision: number): void {
    if (this.libraryId === library && this.revision === revision) {
      return;
    }
    this.libraryId = library;
    this.revision = revision;
    this.generation += 1;
    this.flight = null;
    this.hasMore = false;
    this.cards.set([]);
    this.error.set(null);
    this.loading.set(true);
    void this.request(this.generation, library, null, false);
  }

  continue(): void {
    const library = this.libraryId;
    const last = this.cards().at(-1);
    if (library === null || !this.hasMore || this.loading() || this.error() !== null || last === undefined) {
      return;
    }
    void this.request(this.generation, library, { title: last.title, id: last.id }, true);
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
      last === undefined ? null : { title: last.title, id: last.id },
      last !== undefined,
    );
  }

  private async request(
    generation: number,
    library: LibraryId,
    cursor: LibraryCursor | null,
    append: boolean,
  ): Promise<void> {
    const key = `${generation}:${cursor === null ? 'first' : `${cursor.id}\u0000${cursor.title}`}`;
    if (this.flight === key) {
      return;
    }
    this.flight = key;
    this.loading.set(true);
    try {
      const page = await this.transport.list({ library, cursor });
      if (generation !== this.generation) {
        return;
      }
      this.cards.set(append ? [...this.cards(), ...page.items] : page.items);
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
      }
    }
  }
}
