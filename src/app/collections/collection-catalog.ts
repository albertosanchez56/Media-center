import { Injectable, inject, signal } from '@angular/core';
import { LibraryId } from '../navigation/navigation';
import { describeError } from '../shared/describe-error';
import { Collection, CollectionTransport } from './collection-transport';

@Injectable({ providedIn: 'root' })
export class CollectionCatalog {
  private readonly transport = inject(CollectionTransport);
  private generation = 0;
  private library: LibraryId | null = null;

  readonly collections = signal<Collection[]>([]);
  readonly error = signal<string | null>(null);
  readonly busy = signal(false);
  readonly loading = signal(false);

  show(library: LibraryId): void {
    this.library = library;
    const generation = ++this.generation;
    this.loading.set(true);
    this.error.set(null);
    void this.transport.list(library).then(
      (rows) => {
        if (generation !== this.generation || this.library !== library) {
          return;
        }
        this.collections.set(rows);
        this.loading.set(false);
      },
      (failure: unknown) => {
        if (generation !== this.generation || this.library !== library) {
          return;
        }
        this.error.set(describeError(failure));
        this.loading.set(false);
      },
    );
  }

  byId(id: number): Collection | undefined {
    return this.collections().find((collection) => collection.id === id);
  }

  async create(name: string, library: LibraryId, description: string | null): Promise<Collection | null> {
    return this.write(() => this.transport.create({ name, library, description }), library);
  }

  async update(id: number, name: string, description: string | null): Promise<Collection | null> {
    const library = this.library;
    if (library === null) {
      return null;
    }
    return this.write(() => this.transport.update({ id, name, description }), library);
  }

  async remove(id: number): Promise<boolean> {
    if (this.busy()) {
      return false;
    }
    const library = this.library;
    const generation = ++this.generation;
    this.busy.set(true);
    this.error.set(null);
    try {
      await this.transport.remove(id);
      if (generation !== this.generation || this.library !== library) {
        return false;
      }
      this.collections.update((rows) => rows.filter((row) => row.id !== id));
      return true;
    } catch (failure) {
      if (generation === this.generation) {
        this.error.set(describeError(failure));
      }
      return false;
    } finally {
      this.busy.set(false);
    }
  }

  replace(collection: Collection): void {
    if (this.library !== collection.library) {
      return;
    }
    this.collections.update((rows) => {
      const next = rows.some((row) => row.id === collection.id)
        ? rows.map((row) => (row.id === collection.id ? collection : row))
        : [...rows, collection];
      return sortCollections(next);
    });
  }

  private async write(request: () => Promise<Collection>, library: LibraryId): Promise<Collection | null> {
    if (this.busy()) {
      return null;
    }
    const generation = ++this.generation;
    this.busy.set(true);
    this.error.set(null);
    try {
      const saved = await request();
      if (generation !== this.generation || this.library !== library) {
        return saved;
      }
      this.replace(saved);
      return saved;
    } catch (failure) {
      if (generation === this.generation) {
        this.error.set(describeError(failure));
      }
      return null;
    } finally {
      this.busy.set(false);
    }
  }
}

function sortCollections(rows: Collection[]): Collection[] {
  return [...rows].sort((left, right) => {
    const order = foldAscii(left.name).localeCompare(foldAscii(right.name));
    return order !== 0 ? order : left.id - right.id;
  });
}

function foldAscii(value: string): string {
  return value.replace(/[A-Z]/g, (letter) => letter.toLowerCase());
}
