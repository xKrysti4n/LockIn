import type { ChampionInfo, RuneInfo, RuneTreeInfo, ShardInfo, SpellInfo } from './types';

export function championIconUrl(version: string, key: string): string {
  return `https://ddragon.leagueoflegends.com/cdn/${version}/img/champion/${key}.png`;
}

export function spellIconUrl(version: string, key: string): string {
  return `https://ddragon.leagueoflegends.com/cdn/${version}/img/spell/${key}.png`;
}

export function runeIconUrl(iconPath: string): string {
  return `https://ddragon.leagueoflegends.com/cdn/img/${iconPath}`;
}

export function runeTreeAccent(styleId: number): string {
  switch (styleId) {
    case 8000: // Precision
      return '#c8aa6e';
    case 8100: // Domination
      return '#e84057';
    case 8200: // Sorcery
      return '#8b80f9';
    case 8300: // Inspiration
      return '#0ac8b9';
    case 8400: // Resolve
      return '#4ade80';
    default:
      return '#c8aa6e';
  }
}

export function formatRole(position: string): string {
  switch (position.toLowerCase()) {
    case 'top':
      return 'TOP';
    case 'jungle':
      return 'JGL';
    case 'middle':
    case 'mid':
      return 'MID';
    case 'bottom':
    case 'adc':
      return 'BOT';
    case 'utility':
    case 'support':
      return 'SUP';
    default:
      return 'FILL';
  }
}

export function formatRoleFull(position: string): string {
  switch (position.toLowerCase()) {
    case 'top':
      return 'Top Lane';
    case 'jungle':
      return 'Jungle';
    case 'middle':
    case 'mid':
      return 'Mid Lane';
    case 'bottom':
    case 'adc':
      return 'Bot Lane';
    case 'utility':
    case 'support':
      return 'Support';
    default:
      return 'Flex';
  }
}

export function formatSecondsMMSS(totalSeconds: number): string {
  const safe = Math.max(0, Math.floor(totalSeconds));
  const mins = Math.floor(safe / 60);
  const secs = safe % 60;
  return `${String(mins).padStart(2, '0')}:${String(secs).padStart(2, '0')}`;
}

export function formatMasteryPoints(points: number): string {
  if (points >= 1_000_000) return `${(points / 1_000_000).toFixed(1)}M`;
  if (points >= 1_000) return `${Math.round(points / 1_000)}k`;
  return String(points);
}

export function formatMatchCount(matches: number): string {
  if (matches >= 1_000) return `${(matches / 1_000).toFixed(1)}k`;
  return String(matches);
}

export function findChampion(
  map: Map<number, ChampionInfo>,
  id: number
): ChampionInfo | undefined {
  return id > 0 ? map.get(id) : undefined;
}

export function findSpell(map: Map<number, SpellInfo>, id: number): SpellInfo | undefined {
  return id > 0 ? map.get(id) : undefined;
}

export function findRune(map: Map<number, RuneInfo>, id: number): RuneInfo | undefined {
  return id > 0 ? map.get(id) : undefined;
}

export function findRuneTree(
  map: Map<number, RuneTreeInfo>,
  id: number
): RuneTreeInfo | undefined {
  return id > 0 ? map.get(id) : undefined;
}

export function findShard(map: Map<number, ShardInfo>, id: number): ShardInfo | undefined {
  return id > 0 ? map.get(id) : undefined;
}
