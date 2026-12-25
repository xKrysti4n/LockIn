export type AgentMode = 'live' | 'mock';

export type GamePhase =
  | 'None'
  | 'Lobby'
  | 'Matchmaking'
  | 'ReadyCheck'
  | 'ChampSelect'
  | 'InProgress'
  | 'EndOfGame'
  | { Other: string };

export interface GameQueueInfo {
  id: number;
  name: string;
  shortName: string;
  mapName: string;
  hasRoleSelect: boolean;
  maxPartySize: number;
}

export interface LobbyMember {
  summonerId: number;
  puuid: string;
  summonerName: string;
  isLeader: boolean;
  isLocal: boolean;
  ready: boolean;
  firstPosition: string;
  secondPosition: string;
}

export interface LobbyInvitation {
  invitationId: string;
  toSummonerId: number;
  toSummonerName: string;
  state: string;
}

export interface LobbyState {
  queueId: number;
  queueName: string;
  canStartActivity: boolean;
  isLeader: boolean;
  hasRoleSelect: boolean;
  maxPartySize: number;
  members: LobbyMember[];
  invitations: LobbyInvitation[];
}

export interface FriendInfo {
  summonerId: number;
  puuid: string;
  chatId: string;
  name: string;
  availability: string;
  statusText: string;
}

export interface ReceivedInvite {
  invitationId: string;
  fromSummonerId: number;
  fromName: string;
  queueId: number;
  queueName: string;
  canAccept: boolean;
}

export interface ChatMessage {
  id: string;
  body: string;
  fromMe: boolean;
  timestampMs: number;
}

export interface ChatConversation {
  id: string;
  name: string;
  unreadCount: number;
  messages: ChatMessage[];
}

export interface QueueState {
  timeInQueue: number;
  estimatedQueueTime: number;
  isSearching: boolean;
}

export interface ReadyCheckState {
  state: string;
  playerResponse: string;
  timer: number;
  maxTimer: number;
}

export interface ChampSelectTimer {
  phase: string;
  adjustedTimeLeftInPhase: number;
  totalTimeInPhase: number;
  isInfinite: boolean;
  internalNowInEpochMs: number;
}

export interface TeamSlot {
  cellId: number;
  championId: number;
  championPickIntent: number;
  assignedPosition: string;
  spell1Id: number;
  spell2Id: number;
  selectedSkinId: number;
  summonerName: string;
  isLocalPlayer: boolean;
  isActingNow: boolean;
  currentActionType: string | null;
  hasLockedIn: boolean;
}

export interface ChampAction {
  id: number;
  type: string;
  actorCellId: number;
  championId: number;
  completed: boolean;
  isInProgress: boolean;
  isAllyAction: boolean;
}

export interface SkinInfo {
  id: number;
  num: number;
  name: string;
  owned: boolean;
  splashUrl: string;
  loadingUrl: string;
  isChroma: boolean;
}

export interface TradeOffer {
  id: number;
  cellId: number;
  state: string;
}

export interface ChampSelectState {
  phase: string;
  timer: ChampSelectTimer;
  localPlayerCellId: number;
  assignedPosition: string;
  myTeam: TeamSlot[];
  theirTeam: TeamSlot[];
  myBans: number[];
  theirBans: number[];
  localAction: ChampAction | null;
  pickableChampionIds: number[];
  bannableChampionIds: number[];
  availableSkins: SkinInfo[];
  appliedRunePageName: string | null;
  hasSimultaneousBans: boolean;
  isSpectating: boolean;
  benchEnabled: boolean;
  rerollsRemaining: number;
  benchChampions: number[];
  trades: TradeOffer[];
}

export interface MasteryEntry {
  championId: number;
  championLevel: number;
  championPoints: number;
}

export interface AppState {
  mode: AgentMode;
  lcuConnected: boolean;
  summonerName: string;
  ddragonVersion: string;
  phase: GamePhase;
  lobby: LobbyState | null;
  availableQueues: GameQueueInfo[];
  friends: FriendInfo[];
  receivedInvites: ReceivedInvite[];
  chats: ChatConversation[];
  queue: QueueState | null;
  readyCheck: ReadyCheckState | null;
  champSelect: ChampSelectState | null;
  topMastery: MasteryEntry[];
  serverTimeMs: number;
}

export interface ChampionInfo {
  id: number;
  key: string;
  name: string;
  title: string;
  tags: string[];
}

export interface SpellInfo {
  id: number;
  key: string;
  name: string;
  description: string;
}

export interface RuneInfo {
  id: number;
  key: string;
  name: string;
  icon: string;
  isKeystone: boolean;
}

export interface RuneTreeInfo {
  id: number;
  key: string;
  name: string;
  icon: string;
  runes: RuneInfo[];
}

export interface ShardInfo {
  id: number;
  name: string;
  shortLabel: string;
  icon: string;
}

export interface CatalogData {
  version: string;
  champions: ChampionInfo[];
  spells: SpellInfo[];
  runeTrees: RuneTreeInfo[];
  shards: ShardInfo[];
}

export interface RuneBuild {
  id: string;
  label: string;
  source: string;
  role: string;
  patch: string;
  winRate: number | null;
  pickRate: number | null;
  matches: number | null;
  primaryStyleId: number;
  subStyleId: number;
  selectedPerkIds: number[];
}

export interface RunesResponse {
  championId: number;
  role: string;
  builds: RuneBuild[];
}

export type ServerMessage =
  | { type: 'state'; payload: AppState }
  | { type: 'ack'; requestId?: string | null; ok: boolean; error?: string | null }
  | { type: 'pong'; serverTimeMs: number }
  | { type: 'error'; message: string };

export type ConnectionStatus = 'disconnected' | 'connecting' | 'connected' | 'unauthorized';

export type FlashKey = 'D' | 'F';
