import { describe, it, expect } from 'vitest';
import { filterItemsForStudio, isItemCompatibleWithStudio, type FilterableItem } from './studio_filter';

const mp4Item: FilterableItem = {
  file: { name: 'sample-5s.mp4', type: 'video/mp4' },
  report: { format: 'mp4', mimeType: 'video/mp4' }
};

const m4aItem: FilterableItem = {
  file: { name: 'podcast.m4a', type: 'audio/mp4' },
  report: { format: 'm4a', mimeType: 'audio/mp4' }
};

const jpgItem: FilterableItem = {
  file: { name: 'photo.jpg', type: 'image/jpeg' },
  report: { format: 'jpeg', mimeType: 'image/jpeg' }
};

const zipItem: FilterableItem = {
  file: { name: 'bundle.zip', type: 'application/zip' },
  report: { format: 'zip', mimeType: 'application/zip' }
};

describe('Web Studio Media Category Isolation', () => {
  it('keeps mp4 video files in Video Studio and hides them from Audio Studio', () => {
    const items = [mp4Item, m4aItem, jpgItem, zipItem];

    const video = filterItemsForStudio('video', items);
    expect(video.visible.map((i) => i.file.name)).toEqual(['sample-5s.mp4']);
    expect(video.hiddenCount).toBe(3);

    const audio = filterItemsForStudio('audio', items);
    expect(audio.visible.map((i) => i.file.name)).toEqual(['podcast.m4a']);
    expect(audio.hiddenCount).toBe(3);
  });

  it('isolates images and archives to their compatible studios', () => {
    const items = [mp4Item, m4aItem, jpgItem, zipItem];

    expect(filterItemsForStudio('image', items).visible.map((i) => i.file.name)).toEqual(['photo.jpg']);
    expect(filterItemsForStudio('archive', items).visible.map((i) => i.file.name)).toEqual(['bundle.zip']);
    expect(filterItemsForStudio('workspace', items).hiddenCount).toBe(0);
  });

  it('prevents misclassified video extensions from leaking into audio/image studios', () => {
    const spoofedAudio: FilterableItem = {
      file: { name: 'sample-5s.mp4' },
      report: { format: 'unknown', mimeType: 'application/octet-stream' }
    };
    expect(isItemCompatibleWithStudio('video', spoofedAudio)).toBe(true);
    expect(isItemCompatibleWithStudio('audio', spoofedAudio)).toBe(false);
    expect(isItemCompatibleWithStudio('image', spoofedAudio)).toBe(false);
  });
});
