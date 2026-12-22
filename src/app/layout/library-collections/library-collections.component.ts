import { ChangeDetectionStrategy, Component, computed, effect, inject, input, output, signal } from '@angular/core';
import { CollectionCatalog } from '../../collections/collection-catalog';
import {
  COLLECTION_DESCRIPTION_LIMIT,
  COLLECTION_NAME_LIMIT,
  Collection,
  collectionNameLength,
} from '../../collections/collection-transport';
import { coverUrl } from '../../library/library-card';
import { Library } from '../../navigation/navigation';
import { EmptyStateComponent } from '../../shared/empty-state/empty-state.component';
import { IconComponent } from '../../shared/icon/icon.component';

@Component({
  selector: 'app-library-collections',
  imports: [IconComponent, EmptyStateComponent],
  templateUrl: './library-collections.component.html',
  styleUrl: './library-collections.component.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class LibraryCollectionsComponent {
  private readonly catalog = inject(CollectionCatalog);

  readonly library = input.required<Library>();
  readonly opened = output<number>();

  protected readonly collections = computed(() =>
    this.catalog.collections().filter((collection) => collection.library === this.library().id),
  );
  protected readonly error = this.catalog.error;
  protected readonly busy = this.catalog.busy;
  protected readonly loading = this.catalog.loading;
  protected readonly view = signal<'grid' | 'list'>('grid');
  protected readonly creating = signal(false);
  protected readonly editingId = signal<number | null>(null);
  protected readonly confirmingId = signal<number | null>(null);
  protected readonly draftName = signal('');
  protected readonly draftDescription = signal('');
  protected readonly formError = signal<string | null>(null);
  protected readonly failedCovers = signal<ReadonlySet<number>>(new Set());

  constructor() {
    effect(() => {
      this.catalog.show(this.library().id);
    });
  }

  protected imageOf(collection: Collection): string | null {
    if (this.failedCovers().has(collection.id)) {
      return null;
    }
    return coverUrl(collection.cover);
  }

  protected coverFailed(id: number): void {
    this.failedCovers.update((current) => new Set(current).add(id));
  }

  protected startCreate(): void {
    this.creating.set(true);
    this.editingId.set(null);
    this.confirmingId.set(null);
    this.draftName.set('');
    this.draftDescription.set('');
    this.formError.set(null);
  }

  protected startEdit(collection: Collection): void {
    this.creating.set(false);
    this.confirmingId.set(null);
    this.editingId.set(collection.id);
    this.draftName.set(collection.name);
    this.draftDescription.set(collection.description ?? '');
    this.formError.set(null);
  }

  protected cancelForm(): void {
    this.creating.set(false);
    this.editingId.set(null);
    this.formError.set(null);
  }

  protected onName(event: Event): void {
    const target = event.target;
    this.draftName.set(target instanceof HTMLInputElement ? target.value : '');
  }

  protected onDescription(event: Event): void {
    const target = event.target;
    this.draftDescription.set(target instanceof HTMLTextAreaElement ? target.value : '');
  }

  protected async save(): Promise<void> {
    const problem = formProblem(this.draftName(), this.draftDescription());
    if (problem !== null) {
      this.formError.set(problem);
      return;
    }
    const description = this.draftDescription().trim() === '' ? null : this.draftDescription();
    const saved = this.creating()
      ? await this.catalog.create(this.draftName(), this.library().id, description)
      : await this.catalog.update(this.editingId() ?? 0, this.draftName(), description);
    if (saved !== null) {
      this.cancelForm();
    } else if (this.catalog.error() !== null) {
      this.formError.set(this.catalog.error());
    }
  }

  protected askDelete(id: number): void {
    this.confirmingId.set(id);
    this.creating.set(false);
    this.editingId.set(null);
  }

  protected async confirmDelete(): Promise<void> {
    const id = this.confirmingId();
    if (id === null) {
      return;
    }
    const removed = await this.catalog.remove(id);
    if (removed) {
      this.confirmingId.set(null);
    }
  }
}

function formProblem(name: string, description: string): string | null {
  const trimmed = name.trim();
  if (trimmed === '') {
    return 'El nombre de la colección no puede estar vacío.';
  }
  if (trimmed.includes('\n') || trimmed.includes('\r')) {
    return 'El nombre de la colección tiene que ser una sola línea.';
  }
  if (collectionNameLength(trimmed) > COLLECTION_NAME_LIMIT) {
    return 'El nombre de la colección es demasiado largo.';
  }
  if (collectionNameLength(description.trim()) > COLLECTION_DESCRIPTION_LIMIT) {
    return 'La descripción de la colección es demasiado larga.';
  }
  return null;
}
