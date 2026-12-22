import { TestBed } from '@angular/core/testing';
import { NavigationService } from './navigation.service';

describe('NavigationService', () => {
  let service: NavigationService;

  beforeEach(() => {
    service = TestBed.inject(NavigationService);
  });

  it('should start on the music library', () => {
    expect(service.section()).toBe('music');
    expect(service.currentLibrary()?.name).toBe('Música');
  });

  it('should change the current library', () => {
    service.select('movie');
    expect(service.section()).toBe('movie');
    expect(service.currentLibrary()?.name).toBe('Películas');
  });

  it('should have no current library while diagnostics is shown', () => {
    service.select('diagnostics');
    expect(service.currentLibrary()).toBeNull();
  });

  it('should open a playlist and remember the library', () => {
    service.select('video');
    service.select({ kind: 'playlist', id: 4 });
    expect(service.currentLibrary()).toBeNull();
    expect(service.currentPlaylistId()).toBe(4);
    service.returnToLibrary();
    expect(service.section()).toBe('video');
  });

  it('should stay on the current section when a leave guard blocks the change', () => {
    service.setLeaveGuard(() => true);
    service.select('movie');
    expect(service.section()).toBe('music');
    service.setLeaveGuard(null);
    service.select('movie');
    expect(service.section()).toBe('movie');
  });
});
