import { records as originals } from './catalog-data.js';
import index from './source-index-data.js';

export const auditedSources = new Map(index.sources.map(source => [source.id, source]));
export const auditedTerms = index.terms;
export const unindexedPlots = index.unindexedPlots;

const originalIds = new Set(originals.map(record => record.id));
export const records = [...originals, ...index.sources.filter(source => !originalIds.has(source.id))];
