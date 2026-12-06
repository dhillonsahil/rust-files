import React from 'react';

let currentDraggedPaths: string[] = [];

export function beginDragPaths(e: React.DragEvent, paths: string[]): void {
  currentDraggedPaths = paths;
  try {
    e.dataTransfer.setData('application/x-rustfiles-paths', JSON.stringify(paths));
    e.dataTransfer.setData('text/plain', paths.join('\n'));
    e.dataTransfer.effectAllowed = 'copyMove';
  } catch {
    // Fallback to in-memory drag list when browser restricts dataTransfer
  }
}

export function extractDragPaths(e: React.DragEvent): string[] {
  try {
    const raw = e.dataTransfer.getData('application/x-rustfiles-paths');
    if (raw) {
      const parsed = JSON.parse(raw);
      if (Array.isArray(parsed) && parsed.length > 0) return parsed;
    }
  } catch {
    // Fall through to in-memory payload
  }
  return currentDraggedPaths;
}

export function clearDragPaths(): void {
  currentDraggedPaths = [];
}

export function hasActiveDrag(e: React.DragEvent): boolean {
  if (currentDraggedPaths.length > 0) return true;
  const types = Array.from(e.dataTransfer.types || []);
  return types.includes('application/x-rustfiles-paths') || types.includes('text/plain');
}
