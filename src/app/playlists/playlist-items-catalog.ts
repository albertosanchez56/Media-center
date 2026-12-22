import { Injectable, inject, signal } from '@angular/core';
import { describeError } from '../shared/describe-error';
import { PlaylistAppearance, PlaylistTransport } from './playlist-transport';

@Injectable({ providedIn: 'root' })
export class PlaylistItemsCatalog {
  private readonly transport = inject(PlaylistTransport);
  private generation = 0;
  private playlistId: number | null = null;

  readonly items = signal<PlaylistAppearance[]>([]);
  readonly error = signal<string | null>(null);
  readonly busy = signal(false);
  readonly loading = signal(false);

  show(playlistId: number): void {
    this.playlistId = playlistId;
    const generation = ++this.generation;
    this.loading.set(true);
    this.error.set(null);
    void this.transport.listItems(playlistId).then(
      (rows) => {
        if (generation !== this.generation || this.playlistId !== playlistId) {
          return;
        }
        this.items.set(rows);
        this.loading.set(false);
      },
      (failure: unknown) => {
        if (generation !== this.generation || this.playlistId !== playlistId) {
          return;
        }
        this.error.set(describeError(failure));
        this.loading.set(false);
      },
    );
  }

  async add(playlistId: number, mediaItemIds: number[]): Promise<boolean> {
    return this.write(playlistId, () => this.transport.addItems({ playlistId, mediaItemIds }));
  }

  async remove(playlistId: number, appearanceId: number): Promise<boolean> {
    return this.write(playlistId, () => this.transport.removeItem({ playlistId, appearanceId }));
  }

  async reorder(playlistId: number, appearanceIds: number[]): Promise<boolean> {
    const previousIds = this.items().map((item) => item.id);
    return this.write(playlistId, () =>
      this.transport.reorderItems({ playlistId, previousIds, appearanceIds }),
    );
  }

  appearanceIds(): number[] {
    return this.items().map((item) => item.id);
  }

  private async write(
    playlistId: number,
    request: () => Promise<PlaylistAppearance[]>,
  ): Promise<boolean> {
    if (this.busy()) {
      return false;
    }
    const generation = ++this.generation;
    this.busy.set(true);
    this.error.set(null);
    try {
      const rows = await request();
      if (generation !== this.generation) {
        return false;
      }
      if (this.playlistId === playlistId) {
        this.items.set(rows);
      }
      return true;
    } catch (failure) {
      if (generation !== this.generation) {
        return false;
      }
      const message = describeError(failure);
      this.error.set(message);
      if (message === 'El orden de la playlist ha cambiado.' && this.playlistId === playlistId) {
        this.busy.set(false);
        this.show(playlistId);
      }
      return false;
    } finally {
      this.busy.set(false);
    }
  }
}
