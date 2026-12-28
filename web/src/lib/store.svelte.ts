import { alerts } from './alerts';
import { wakeLock } from './wakelock.svelte';
import type {
  AppState,
  CatalogData,
  ChampionInfo,
  ConnectionStatus,
  FlashKey,
  RuneBuild,
  RuneInfo,
  RunesResponse,
  RuneTreeInfo,
  ServerMessage,
  ShardInfo,
  SpellInfo,
} from './types';

const TOKEN_STORAGE_KEY = 'lockin_token';
const AGENT_URL_STORAGE_KEY = 'lockin_agent_url';
const FLASH_KEY_STORAGE = 'lockin_flash_key';
const FLASH_SPELL_ID = 4;

function normalizeAgentUrl(raw: string): string {
  const trimmed = raw.trim().replace(/\/+$/, '');
  if (!trimmed) return '';
  if (/^https?:\/\//i.test(trimmed)) return trimmed;
  return `https://${trimmed}`;
}

class LockInStore {
  token = $state<string>('');
  agentUrl = $state<string>('');
  connectionStatus = $state<ConnectionStatus>('disconnected');
  appState = $state<AppState | null>(null);
  catalog = $state<CatalogData | null>(null);
  toast = $state<{ message: string; kind: 'info' | 'error' | 'success' } | null>(null);
  soundEnabled = $state<boolean>(alerts.isEnabled());
  flashKey = $state<FlashKey>('D');
  nowMs = $state<number>(Date.now());
  busyAction = $state<boolean>(false);
  lastAppliedBuildId = $state<string | null>(null);
  chatOpen = $state<boolean>(false);
  activeChatId = $state<string | null>(null);
  private seenInviteIds = new Set<string>();
  private seenMessageIds = new Set<string>();
  private chatPrimed = false;

  private ws: WebSocket | null = null;
  private reconnectTimer: ReturnType<typeof setTimeout> | null = null;
  private reconnectAttempt = 0;
  private clockTimer: ReturnType<typeof setInterval> | null = null;
  private pingTimer: ReturnType<typeof setInterval> | null = null;
  private toastTimer: ReturnType<typeof setTimeout> | null = null;
  private stateReceivedAtMs = Date.now();
  private lastPhaseKey = '';
  private lastActiveActionId: number | null = null;
  private runesCache = new Map<string, RuneBuild[]>();

  championMap = $derived.by(() => {
    const map = new Map<number, ChampionInfo>();
    if (this.catalog) {
      for (const c of this.catalog.champions) {
        map.set(c.id, c);
      }
    }
    return map;
  });

  spellMap = $derived.by(() => {
    const map = new Map<number, SpellInfo>();
    if (this.catalog) {
      for (const s of this.catalog.spells) {
        map.set(s.id, s);
      }
    }
    return map;
  });

  runeTreeMap = $derived.by(() => {
    const map = new Map<number, RuneTreeInfo>();
    if (this.catalog?.runeTrees) {
      for (const t of this.catalog.runeTrees) {
        map.set(t.id, t);
      }
    }
    return map;
  });

  runeMap = $derived.by(() => {
    const map = new Map<number, RuneInfo>();
    if (this.catalog?.runeTrees) {
      for (const t of this.catalog.runeTrees) {
        for (const r of t.runes) {
          map.set(r.id, r);
        }
      }
    }
    return map;
  });

  shardMap = $derived.by(() => {
    const map = new Map<number, ShardInfo>();
    if (this.catalog?.shards) {
      for (const s of this.catalog.shards) {
        map.set(s.id, s);
      }
    }
    return map;
  });

  ddragonVersion = $derived(this.catalog?.version || this.appState?.ddragonVersion || '16.24.1');

  totalUnread = $derived(
    (this.appState?.chats ?? []).reduce((sum, c) => sum + (c.unreadCount || 0), 0)
  );

  readyCheckRemainingSec = $derived.by(() => {
    const rc = this.appState?.readyCheck;
    if (!rc) return 0;
    const elapsedSinceState = Math.max(0, (this.nowMs - this.stateReceivedAtMs) / 1000);
    const currentTimer = rc.timer + (rc.playerResponse === 'None' ? elapsedSinceState : 0);
    return Math.max(0, rc.maxTimer - currentTimer);
  });

  champSelectRemainingSec = $derived.by(() => {
    const cs = this.appState?.champSelect;
    if (!cs) return 0;
    if (cs.timer.isInfinite) return 99;
    const elapsedSinceState = Math.max(0, this.nowMs - this.stateReceivedAtMs);
    const msLeft = Math.max(0, cs.timer.adjustedTimeLeftInPhase - elapsedSinceState);
    return msLeft / 1000;
  });

  queueElapsedSec = $derived.by(() => {
    const q = this.appState?.queue;
    if (!q) return 0;
    if (!q.isSearching) return q.timeInQueue;
    const elapsedSinceState = Math.max(0, (this.nowMs - this.stateReceivedAtMs) / 1000);
    return q.timeInQueue + elapsedSinceState;
  });

  /** Effective HTTP base URL of the PC agent (remote tunnel URL or same-origin). */
  getApiBase(): string {
    if (this.agentUrl) return this.agentUrl;
    if (typeof window !== 'undefined') return window.location.origin;
    return '';
  }

  apiUrl(path: string): string {
    const cleanPath = path.startsWith('/') ? path : `/${path}`;
    return `${this.getApiBase()}${cleanPath}`;
  }

  init(): void {
    if (typeof window === 'undefined') return;

    const savedFlash = localStorage.getItem(FLASH_KEY_STORAGE);
    if (savedFlash === 'D' || savedFlash === 'F') {
      this.flashKey = savedFlash;
    }

    const params = new URLSearchParams(window.location.search);
    const urlToken = params.get('token')?.trim();
    const urlAgent = params.get('agent')?.trim();

    let dirtyQuery = false;
    if (urlAgent) {
      const normalized = normalizeAgentUrl(urlAgent);
      localStorage.setItem(AGENT_URL_STORAGE_KEY, normalized);
      this.agentUrl = normalized;
      params.delete('agent');
      dirtyQuery = true;
    } else {
      this.agentUrl = localStorage.getItem(AGENT_URL_STORAGE_KEY) || '';
    }

    if (urlToken) {
      localStorage.setItem(TOKEN_STORAGE_KEY, urlToken);
      this.token = urlToken;
      params.delete('token');
      dirtyQuery = true;
    } else {
      this.token = localStorage.getItem(TOKEN_STORAGE_KEY) || '';
    }

    if (dirtyQuery) {
      const cleaned =
        window.location.pathname + (params.toString() ? `?${params.toString()}` : '');
      window.history.replaceState({}, '', cleaned);
    }

    const unlockOnce = () => {
      alerts.unlock();
      window.removeEventListener('pointerdown', unlockOnce);
    };
    window.addEventListener('pointerdown', unlockOnce, { passive: true });

    if (!this.clockTimer) {
      this.clockTimer = setInterval(() => {
        this.nowMs = Date.now();
      }, 100);
    }

    if (this.token) {
      void this.connectWithToken(this.token, this.agentUrl);
    }
  }

  async connectWithToken(newToken: string, newAgentUrl?: string): Promise<void> {
    const trimmed = newToken.trim();
    if (!trimmed) return;
    this.token = trimmed;
    localStorage.setItem(TOKEN_STORAGE_KEY, trimmed);

    if (newAgentUrl !== undefined) {
      const normalized = normalizeAgentUrl(newAgentUrl);
      this.agentUrl = normalized;
      if (normalized) {
        localStorage.setItem(AGENT_URL_STORAGE_KEY, normalized);
      } else {
        localStorage.removeItem(AGENT_URL_STORAGE_KEY);
      }
    }

    this.reconnectAttempt = 0;
    this.runesCache.clear();
    await this.loadCatalog();
    this.openWebSocket();
  }

  disconnectAndForget(): void {
    this.closeWebSocket();
    this.token = '';
    this.agentUrl = '';
    this.appState = null;
    this.connectionStatus = 'disconnected';
    localStorage.removeItem(TOKEN_STORAGE_KEY);
    localStorage.removeItem(AGENT_URL_STORAGE_KEY);
  }

  toggleSound(): void {
    const next = !this.soundEnabled;
    this.soundEnabled = next;
    alerts.setEnabled(next);
  }

  setFlashKey(key: FlashKey): void {
    if (this.flashKey === key) return;
    this.flashKey = key;
    localStorage.setItem(FLASH_KEY_STORAGE, key);
    alerts.playTick();

    const localSlot = this.appState?.champSelect?.myTeam.find((s) => s.isLocalPlayer);
    if (localSlot) {
      const s1 = localSlot.spell1Id;
      const s2 = localSlot.spell2Id;
      if (key === 'D' && s2 === FLASH_SPELL_ID) {
        this.setSpells(s2, s1);
      } else if (key === 'F' && s1 === FLASH_SPELL_ID) {
        this.setSpells(s2, s1);
      }
    }
  }

  showToast(message: string, kind: 'info' | 'error' | 'success' = 'info'): void {
    this.toast = { message, kind };
    if (this.toastTimer) clearTimeout(this.toastTimer);
    this.toastTimer = setTimeout(() => {
      this.toast = null;
    }, 3000);
  }

  async fetchRunes(championId: number, role: string): Promise<RuneBuild[]> {
    if (championId <= 0 || !this.token) return [];
    const normRole = role || 'middle';
    const key = `${championId}:${normRole}`;
    const cached = this.runesCache.get(key);
    if (cached) return cached;

    try {
      const url = this.apiUrl(
        `/api/runes?championId=${championId}&role=${encodeURIComponent(normRole)}&token=${encodeURIComponent(this.token)}`
      );
      const res = await fetch(url, { headers: { 'X-Pinggy-No-Screen': 'true' } });
      if (!res.ok) return [];
      const data = (await res.json()) as RunesResponse;
      this.runesCache.set(key, data.builds);
      return data.builds;
    } catch {
      return [];
    }
  }

  private async loadCatalog(): Promise<void> {
    try {
      const res = await fetch(this.apiUrl(`/api/catalog?token=${encodeURIComponent(this.token)}`), {
        headers: { 'X-Pinggy-No-Screen': 'true' },
      });
      if (res.status === 401) {
        this.connectionStatus = 'unauthorized';
        this.showToast('Invalid pairing token. Rescan the QR code.', 'error');
        return;
      }
      if (res.ok) {
        this.catalog = (await res.json()) as CatalogData;
      }
    } catch {
      // Will retry on next connect
    }
  }

  private openWebSocket(): void {
    this.closeWebSocket();
    if (!this.token) return;

    this.connectionStatus = 'connecting';
    const base = new URL(this.getApiBase());
    const proto = base.protocol === 'https:' ? 'wss:' : 'ws:';
    const wsUrl = `${proto}//${base.host}/ws?token=${encodeURIComponent(this.token)}`;

    const ws = new WebSocket(wsUrl);
    this.ws = ws;

    ws.onopen = () => {
      this.connectionStatus = 'connected';
      this.reconnectAttempt = 0;
      if (!this.catalog) {
        void this.loadCatalog();
      }
      this.pingTimer = setInterval(() => {
        if (this.ws?.readyState === WebSocket.OPEN) {
          this.ws.send(JSON.stringify({ type: 'ping' }));
        }
      }, 20_000);
    };

    ws.onmessage = (event) => {
      try {
        const msg = JSON.parse(event.data as string) as ServerMessage;
        this.handleServerMessage(msg);
      } catch {
        // Ignore malformed frame
      }
    };

    ws.onclose = (ev) => {
      if (this.pingTimer) {
        clearInterval(this.pingTimer);
        this.pingTimer = null;
      }
      if (this.connectionStatus === 'unauthorized') return;

      this.connectionStatus = 'disconnected';
      if (ev.code !== 1000 && this.token) {
        const delay = Math.min(8000, 800 * Math.pow(1.5, this.reconnectAttempt));
        this.reconnectAttempt += 1;
        this.reconnectTimer = setTimeout(() => {
          this.openWebSocket();
        }, delay);
      }
    };

    ws.onerror = () => {};
  }

  private closeWebSocket(): void {
    if (this.reconnectTimer) {
      clearTimeout(this.reconnectTimer);
      this.reconnectTimer = null;
    }
    if (this.pingTimer) {
      clearInterval(this.pingTimer);
      this.pingTimer = null;
    }
    if (this.ws) {
      this.ws.onclose = null;
      this.ws.close(1000);
      this.ws = null;
    }
  }

  private handleServerMessage(msg: ServerMessage): void {
    if (msg.type === 'state') {
      this.stateReceivedAtMs = Date.now();
      this.nowMs = this.stateReceivedAtMs;
      this.handlePhaseTransitions(msg.payload);
      this.handleSocialUpdates(msg.payload);
      this.appState = msg.payload;
      return;
    }

    if (msg.type === 'ack') {
      this.busyAction = false;
      if (!msg.ok && msg.error) {
        this.showToast(msg.error, 'error');
      }
      return;
    }

    if (msg.type === 'error') {
      this.busyAction = false;
      this.showToast(msg.message, 'error');
    }
  }

  private handlePhaseTransitions(next: AppState): void {
    const phaseKey = typeof next.phase === 'string' ? next.phase : next.phase.Other;

    const shouldKeepAwake =
      next.lcuConnected &&
      (phaseKey === 'Matchmaking' || phaseKey === 'ReadyCheck' || phaseKey === 'ChampSelect');
    if (shouldKeepAwake) {
      void wakeLock.acquire();
    }

    if (phaseKey === 'ReadyCheck' && this.lastPhaseKey !== 'ReadyCheck') {
      alerts.playReadyCheck();
    }

    const localAction = next.champSelect?.localAction;
    if (
      phaseKey === 'ChampSelect' &&
      localAction &&
      localAction.isInProgress &&
      !localAction.completed &&
      this.lastActiveActionId !== localAction.id
    ) {
      alerts.playYourTurn();
      this.lastActiveActionId = localAction.id;
    } else if (phaseKey !== 'ChampSelect') {
      this.lastActiveActionId = null;
      this.lastAppliedBuildId = null;
    }

    this.lastPhaseKey = phaseKey;
  }

  private handleSocialUpdates(next: AppState): void {
    // New lobby invites -> sound + vibration
    let newInvite = false;
    for (const inv of next.receivedInvites ?? []) {
      if (!this.seenInviteIds.has(inv.invitationId)) {
        this.seenInviteIds.add(inv.invitationId);
        newInvite = true;
      }
    }
    if (newInvite) {
      alerts.playYourTurn();
      navigator.vibrate?.([120, 60, 120]);
    }

    // New incoming chat messages
    let newIncoming = false;
    for (const conv of next.chats ?? []) {
      for (const m of conv.messages) {
        const key = `${conv.id}|${m.id}`;
        if (this.seenMessageIds.has(key)) continue;
        this.seenMessageIds.add(key);
        if (this.chatPrimed && !m.fromMe) {
          const viewing = this.chatOpen && this.activeChatId === conv.id;
          if (!viewing) newIncoming = true;
        }
      }
      // Keep the open conversation marked as read
      if (this.chatOpen && this.activeChatId === conv.id && conv.unreadCount > 0) {
        this.sendCommand({ type: 'open_chat', chatId: conv.id });
      }
    }
    if (newIncoming) {
      alerts.playTick();
      navigator.vibrate?.(60);
    }
    this.chatPrimed = true;
  }

  private sendCommand(payload: Record<string, unknown>, markBusy = false): void {
    if (!this.ws || this.ws.readyState !== WebSocket.OPEN) {
      this.showToast('Not connected to PC agent', 'error');
      return;
    }
    if (markBusy) this.busyAction = true;
    const requestId = `${Date.now()}-${Math.random().toString(36).slice(2, 7)}`;
    this.ws.send(JSON.stringify({ ...payload, requestId }));
  }

  createLobby(queueId: number): void {
    alerts.playTick();
    this.sendCommand({ type: 'create_lobby', queueId }, true);
  }

  leaveLobby(): void {
    alerts.playTick();
    this.sendCommand({ type: 'leave_lobby' }, true);
  }

  setPositions(firstPreference: string, secondPreference: string): void {
    alerts.playTick();
    this.sendCommand({ type: 'set_positions', firstPreference, secondPreference });
  }

  inviteFriend(summonerId: number, name: string): void {
    alerts.playConfirm();
    this.sendCommand({ type: 'invite_friend', summonerId });
    this.showToast(`Invited ${name}`, 'success');
  }

  startQueue(): void {
    alerts.playConfirm();
    this.sendCommand({ type: 'start_queue' }, true);
  }

  cancelQueue(): void {
    alerts.playTick();
    this.sendCommand({ type: 'cancel_queue' }, true);
  }

  refreshFriends(): void {
    this.sendCommand({ type: 'refresh_friends' });
  }

  acceptInvite(invitationId: string): void {
    alerts.playConfirm();
    this.sendCommand({ type: 'accept_invite', invitationId }, true);
  }

  declineInvite(invitationId: string): void {
    alerts.playTick();
    this.sendCommand({ type: 'decline_invite', invitationId });
  }

  /** Open the chat drawer (conversation list, or a specific conversation). */
  openChat(chatId: string | null = null): void {
    this.chatOpen = true;
    this.activeChatId = chatId;
    if (chatId) this.sendCommand({ type: 'open_chat', chatId });
  }

  closeChat(): void {
    this.chatOpen = false;
    this.activeChatId = null;
  }

  sendChat(chatId: string, body: string): boolean {
    const text = body.trim();
    if (!text) return false;
    if (!this.ws || this.ws.readyState !== WebSocket.OPEN) {
      this.showToast('Not connected to PC agent', 'error');
      return false;
    }
    this.sendCommand({ type: 'send_chat', chatId, body: text.slice(0, 500) });
    return true;
  }

  acceptReadyCheck(): void {
    alerts.playConfirm();
    this.sendCommand({ type: 'accept_ready_check' }, true);
  }

  declineReadyCheck(): void {
    alerts.playTick();
    this.sendCommand({ type: 'decline_ready_check' }, true);
  }

  hoverChampion(championId: number): void {
    alerts.playTick();
    this.sendCommand({ type: 'hover_champion', championId });
  }

  lockChampion(championId: number): void {
    alerts.playConfirm();
    this.sendCommand({ type: 'lock_champion', championId }, true);
  }

  setSpells(spell1Id: number, spell2Id: number): void {
    alerts.playTick();
    this.sendCommand({ type: 'set_spells', spell1Id, spell2Id });
  }

  applyRunes(championName: string, build: RuneBuild): void {
    alerts.playConfirm();
    const pageName = `LockIn: ${championName}`;
    this.lastAppliedBuildId = build.id;
    this.sendCommand(
      {
        type: 'apply_runes',
        name: pageName,
        primaryStyleId: build.primaryStyleId,
        subStyleId: build.subStyleId,
        selectedPerkIds: build.selectedPerkIds,
      },
      true
    );
    this.showToast(`Imported ${pageName}`, 'success');
  }

  selectSkin(skinId: number): void {
    alerts.playTick();
    this.sendCommand({ type: 'select_skin', skinId });
  }

  rerollChampion(): void {
    alerts.playConfirm();
    this.sendCommand({ type: 'reroll_champion' }, true);
  }

  swapBenchChampion(championId: number, name: string): void {
    alerts.playConfirm();
    this.sendCommand({ type: 'swap_bench_champion', championId }, true);
    this.showToast(`Swapped to ${name}`, 'success');
  }

  requestTrade(tradeId: number, name: string): void {
    alerts.playTick();
    this.sendCommand({ type: 'request_trade', tradeId });
    this.showToast(`Requested swap for ${name}`, 'info');
  }

  acceptTrade(tradeId: number): void {
    alerts.playConfirm();
    this.sendCommand({ type: 'accept_trade', tradeId }, true);
  }

  declineTrade(tradeId: number): void {
    alerts.playTick();
    this.sendCommand({ type: 'decline_trade', tradeId });
  }

  pickSecondarySpell(spellId: number): void {
    const localSlot = this.appState?.champSelect?.myTeam.find((s) => s.isLocalPlayer);
    const cur1 = localSlot?.spell1Id ?? (this.flashKey === 'D' ? FLASH_SPELL_ID : 14);
    const cur2 = localSlot?.spell2Id ?? (this.flashKey === 'F' ? FLASH_SPELL_ID : 14);

    if (spellId === FLASH_SPELL_ID) {
      if (this.flashKey === 'D') {
        this.setSpells(FLASH_SPELL_ID, cur2 === FLASH_SPELL_ID ? cur1 : cur2);
      } else {
        this.setSpells(cur1 === FLASH_SPELL_ID ? cur2 : cur1, FLASH_SPELL_ID);
      }
      return;
    }

    if (this.flashKey === 'D') {
      this.setSpells(cur1 === spellId ? FLASH_SPELL_ID : cur1, spellId);
    } else {
      this.setSpells(spellId, cur2 === spellId ? FLASH_SPELL_ID : cur2);
    }
  }

  mockAction(action: string): void {
    alerts.playTick();
    this.sendCommand({ type: 'mock_action', action });
  }
}

export const store = new LockInStore();
