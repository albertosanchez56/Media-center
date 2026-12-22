import { Injectable, inject, signal } from '@angular/core';
import { describeError } from '../shared/describe-error';
import { CollectionCatalog } from './collection-catalog';
import {
  Collection,
  CollectionCard,
  CollectionCursor,
  CollectionSort,
  CollectionTransport,
} from './collection-transport';

@Injectable({ providedIn: 'root' })
export class CollectionItemsCatalog {
  private readonly transport = inject(CollectionTransport);
  private readonly collections = inject(CollectionCatalog);
  private generation = 0;
  private collectionId: number | null = null;
  private sort: CollectionSort = 'title';
  private hasMore = false;

  readonly items = signal<CollectionCard[]>([]);
  readonly error = signal<string | null>(null);
  readonly busy = signal(false);
  readonly loading = signal(false);

  show(collectionId: number, sort: CollectionSort): void {
    this.collectionId = collectionId;
    this.sort = sort;
    const generation = ++this.generation;
    this.hasMore = false;
    this.items.set([]);
    this.loading.set(true);
    this.error.set(null);
    void this.request(generation, collectionId, sort, null, false);
  }

  continue(): void {
    const collectionId = this.collectionId;
    const last = this.items().at(-1);
    if (collectionId === null || !this.hasMore || this.loading() || last === undefined) {
      return;
    }
    void this.request(
      this.generation,
      collectionId,
      this.sort,
      { year: last.year, title: last.title, id: last.id },
      true,
    );
  }

  async add(collectionId: number, mediaItemIds: number[]): Promise<boolean> {
    return this.write(collectionId, () => this.transport.addItems({ collectionId, mediaItemIds }));
  }

  async remove(collectionId: number, mediaItemId: number): Promise<boolean> {
    return this.write(collectionId, () => this.transport.removeItem({ collectionId, mediaItemId }));
  }

  private async write(
    collectionId: number,
    request: () => Promise<Collection>,
  ): Promise<boolean> {
    if (this.busy()) {
      return false;
    }
    const generation = ++this.generation;
    this.busy.set(true);
    this.error.set(null);
    try {
      const saved = await request();
      if (generation !== this.generation) {
        return false;
      }
      this.collections.replace(saved);
      if (this.collectionId === collectionId) {
        this.show(collectionId, this.sort);
      }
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

  private async request(
    generation: number,
    collectionId: number,
    sort: CollectionSort,
    cursor: CollectionCursor | null,
    append: boolean,
  ): Promise<void> {
    this.loading.set(true);
    try {
      const page = await this.transport.listItems({ collectionId, sort, cursor });
      if (generation !== this.generation || this.collectionId !== collectionId || this.sort !== sort) {
        return;
      }
      this.items.set(append ? [...this.items(), ...page.items] : page.items);
      this.hasMore = page.hasMore && page.items.length > 0;
      this.error.set(null);
    } catch (failure) {
      if (generation !== this.generation || this.collectionId !== collectionId) {
        return;
      }
      this.hasMore = false;
      this.error.set(describeError(failure));
    } finally {
      if (generation === this.generation) {
        this.loading.set(false);
      }
    }
  }
}
