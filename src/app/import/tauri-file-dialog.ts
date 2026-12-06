import { Injectable } from '@angular/core';
import { open } from '@tauri-apps/plugin-dialog';
import { FileDialog } from './file-dialog';

@Injectable({ providedIn: 'root' })
export class TauriFileDialog extends FileDialog {
  openFiles(): Promise<string | string[] | null> {
    return open({
      title: 'Elegir archivos',
      multiple: true,
      directory: false,
    });
  }

  openFolder(): Promise<string | string[] | null> {
    return open({
      title: 'Elegir carpeta',
      multiple: false,
      directory: true,
    });
  }

  openFile(): Promise<string | string[] | null> {
    return open({
      title: 'Elegir un archivo de la biblioteca',
      multiple: false,
      directory: false,
    });
  }

  openImage(): Promise<string | null> {
    return open({
      title: 'Elegir portada',
      multiple: false,
      directory: false,
      filters: [{ name: 'Imágenes', extensions: ['jpg', 'jpeg', 'png', 'gif', 'bmp'] }],
    }).then((selected) => (typeof selected === 'string' ? selected : null));
  }
}
