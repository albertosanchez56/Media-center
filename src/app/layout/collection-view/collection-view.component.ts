import {
  ChangeDetectionStrategy,
  Component,
  effect,
  inject,
  input,
  output,
  signal,
} from '@angular/core';
import { CollectionCatalog } from '../../collections/collection-catalog';
import { CollectionItemsCatalog } from '../../collections/collection-items-catalog';
import { CollectionCard, CollectionSort, CollectionTransport } from '../../collections/collection-transport';
import { coverUrl, displayTitle, formatDuration } from '../../library/library-card';
import { Library } from '../../navigation/navigation';
import { describeError } from '../../shared/describe-error';
import { EmptyStateComponent } from '../../shared/empty-state/empty-state.component';
import { IconComponent } from '../../shared/icon/icon.component';
import { CollectionPickerComponent } from '../collection-picker/collection-picker.component';

@Component({
  selector: 'app-collection-view',
  imports: [IconComponent, EmptyStateComponent, CollectionPickerComponent],
  templateUrl: './collection-view.component.html',
  styleUrl: './collection-view.component.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CollectionViewComponent {
  private readonly transport = inject(CollectionTransport);
  private readonly catalog = inject(CollectionCatalog);
  private readonly itemsCatalog = inject(CollectionItemsCatalog);
  private generation = 0;

  readonly collectionId = input.required<number>();
  readonly library = input.required<Library>();
  readonly closed = output<void>();
  readonly openedCard = output<CollectionCard>();

  protected readonly collection = signal<{ id: number; name: string; description: string | null } | null>(null);
  protected readonly loadError = signal<string | null>(null);
  protected readonly items = this.itemsCatalog.items;
  protected readonly itemsError = this.itemsCatalog.error;
  protected readonly loading = this.itemsCatalog.loading;
  protected readonly busy = this.itemsCatalog.busy;
  protected readonly sort = signal<CollectionSort>('title');
  protected readonly view = signal<'grid' | 'list'>('grid');
  protected readonly picking = signal(false);
  protected readonly failedCovers = signal<ReadonlySet<number>>(new Set());

  constructor() {
    effect(() => {
      const id = this.collectionId();
      const library = this.library().id;
      this.sort.set('title');
      this.picking.set(false);
      void this.load(id, library);
      this.itemsCatalog.show(id, 'title');
    });
  }

  protected shownTitle(card: CollectionCard): string {
    return displayTitle(card.title);
  }

  protected shownDuration(card: CollectionCard): string | null {
    return formatDuration(card.durationMs);
  }

  protected imageOf(card: CollectionCard): string | null {
    if (this.failedCovers().has(card.id)) {
      return null;
    }
    return coverUrl(card.cover);
  }

  protected coverFailed(id: number): void {
    this.failedCovers.update((current) => new Set(current).add(id));
  }

  protected changeSort(sort: CollectionSort): void {
    this.sort.set(sort);
    this.itemsCatalog.show(this.collectionId(), sort);
  }

  protected async removeCard(id: number): Promise<void> {
    if (this.busy()) {
      return;
    }
    await this.itemsCatalog.remove(this.collectionId(), id);
    const current = this.catalog.byId(this.collectionId());
    if (current !== undefined) {
      this.collection.set(current);
    }
  }

  protected loadMore(): void {
    this.itemsCatalog.continue();
  }

  private async load(id: number, library: string): Promise<void> {
    const generation = ++this.generation;
    this.loadError.set(null);
    try {
      const collection = await this.transport.get(id);
      if (generation !== this.generation || this.collectionId() !== id) {
        return;
      }
      if (collection.library !== library) {
        this.collection.set(null);
        this.loadError.set('La colección no está en esta biblioteca.');
        return;
      }
      this.collection.set(collection);
      this.catalog.replace(collection);
    } catch (failure) {
      if (generation !== this.generation) {
        return;
      }
      this.collection.set(null);
      this.loadError.set(describeError(failure));
    }
  }
}
