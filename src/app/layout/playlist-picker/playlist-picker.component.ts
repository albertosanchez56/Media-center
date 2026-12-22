import {
  ChangeDetectionStrategy,
  Component,
  DestroyRef,
  OnInit,
  inject,
  input,
  output,
  signal,
} from '@angular/core';
import { coverUrl, displayTitle } from '../../library/library-card';
import { LibraryCard, LibraryCursor, LibraryTransport } from '../../library/library-transport';
import { Library, LibraryId } from '../../navigation/navigation';
import { PlaylistItemsCatalog } from '../../playlists/playlist-items-catalog';
import { describeError } from '../../shared/describe-error';
import { EmptyStateComponent } from '../../shared/empty-state/empty-state.component';
import { IconComponent } from '../../shared/icon/icon.component';

@Component({
  selector: 'app-playlist-picker',
  imports: [IconComponent, EmptyStateComponent],
  templateUrl: './playlist-picker.component.html',
  styleUrl: './playlist-picker.component.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PlaylistPickerComponent implements OnInit {
  private readonly transport = inject(LibraryTransport);
  private readonly items = inject(PlaylistItemsCatalog);
  private readonly destroyRef = inject(DestroyRef);
  private generation = 0;
  private searchTimer: ReturnType<typeof setTimeout> | null = null;

  readonly library = input.required<Library>();
  readonly playlistId = input.required<number>();
  readonly closed = output<void>();
  readonly added = output<void>();

  protected readonly cards = signal<LibraryCard[]>([]);
  protected readonly selected = signal<number[]>([]);
  protected readonly query = signal('');
  protected readonly favoritesOnly = signal(false);
  protected readonly view = signal<'grid' | 'list'>('grid');
  protected readonly loading = signal(false);
  protected readonly error = signal<string | null>(null);
  protected readonly hasMore = signal(false);
  protected readonly failedCovers = signal<ReadonlySet<number>>(new Set());
  protected readonly busy = this.items.busy;

  ngOnInit(): void {
    this.reload();
    this.destroyRef.onDestroy(() => {
      if (this.searchTimer !== null) {
        clearTimeout(this.searchTimer);
      }
    });
  }

  protected shownTitle(card: LibraryCard): string {
    return displayTitle(card.title);
  }

  protected imageOf(card: LibraryCard): string | null {
    if (this.failedCovers().has(card.id)) {
      return null;
    }
    return coverUrl(card.cover);
  }

  protected coverFailed(id: number): void {
    this.failedCovers.update((current) => new Set(current).add(id));
  }

  protected onSearch(event: Event): void {
    const target = event.target;
    const value = target instanceof HTMLInputElement ? target.value : '';
    this.query.set(value);
    if (this.searchTimer !== null) {
      clearTimeout(this.searchTimer);
    }
    this.searchTimer = setTimeout(() => {
      this.searchTimer = null;
      this.reload();
    }, 300);
  }

  protected toggleFavorites(): void {
    this.favoritesOnly.update((value) => !value);
    this.reload();
  }

  protected toggle(card: LibraryCard): void {
    this.selected.update((ids) =>
      ids.includes(card.id) ? ids.filter((id) => id !== card.id) : [...ids, card.id],
    );
  }

  protected isSelected(id: number): boolean {
    return this.selected().includes(id);
  }

  protected loadMore(): void {
    const last = this.cards().at(-1);
    if (!this.hasMore() || this.loading() || last === undefined) {
      return;
    }
    void this.request({ title: last.title, id: last.id }, true);
  }

  protected cancel(): void {
    this.closed.emit();
  }

  protected async confirm(): Promise<void> {
    const ids = this.selected();
    if (ids.length === 0 || this.busy()) {
      return;
    }
    const saved = await this.items.add(this.playlistId(), ids);
    if (saved) {
      this.added.emit();
    } else if (this.items.error() !== null) {
      this.error.set(this.items.error());
    }
  }

  private reload(): void {
    this.cards.set([]);
    this.hasMore.set(false);
    void this.request(null, false);
  }

  private async request(cursor: LibraryCursor | null, append: boolean): Promise<void> {
    const generation = ++this.generation;
    const library: LibraryId = this.library().id;
    this.loading.set(true);
    this.error.set(null);
    try {
      const page = await this.transport.list({
        library,
        query: this.query().trim(),
        favoritesOnly: this.favoritesOnly(),
        cursor,
      });
      if (generation !== this.generation) {
        return;
      }
      this.cards.set(append ? [...this.cards(), ...page.items] : page.items);
      this.hasMore.set(page.hasMore && page.items.length > 0);
    } catch (failure) {
      if (generation !== this.generation) {
        return;
      }
      this.error.set(describeError(failure));
    } finally {
      if (generation === this.generation) {
        this.loading.set(false);
      }
    }
  }
}
