export const esc = (value = '') => String(value ?? '').replace(/[&<>"']/g, char => ({
  '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;',
}[char]));

export const icon = name => `<i class="icon" aria-hidden="true">${icons[name] || ''}</i>`;
export const button = (label, action, image, style = '', extra = '') =>
  `<button type="button" class="button ${style}" data-action="${esc(action)}" ${extra}>${image ? icon(image) : ''}${esc(t(label))}</button>`;
export const badge = (text, color = '') => `<span class="badge ${color}"><span></span>${esc(t(text))}</span>`;
export const selectControl = (name, options, value, attrs = '', translate = true) =>
  `<span class="select-control"><select name="${esc(name)}" ${attrs}>${options.map(([id, text]) =>
    `<option value="${esc(id)}" ${String(value) === String(id) ? 'selected' : ''}>${esc(translate ? t(text) : text)}</option>`).join('')}</select><span class="select-chevron" aria-hidden="true"></span></span>`;
export const select = (name, label, options, value, attrs = '') =>
  `<label>${esc(t(label))}${selectControl(name, options, value, attrs)}</label>`;
export const field = (name, label, value = '', type = 'text', attrs = '') =>
  `<label>${esc(t(label))}<input name="${name}" type="${type}" value="${esc(value)}" ${attrs}></label>`;
export const empty = (image, label, hint, action = '') =>
  `<div class="empty"><div class="empty-icon">${icon(image)}</div><strong>${esc(t(label))}</strong><p>${esc(t(hint))}</p>${action}</div>`;
export const fmtBytes = (value) => {
  if (value == null) return '—';
  if (value < 1024) return `${value} B`;
  const exponent = Math.min(4, Math.floor(Math.log(value) / Math.log(1024)));
  return `${(value / 1024 ** exponent).toFixed(exponent === 1 ? 0 : 1)} ${['B', 'KiB', 'MiB', 'GiB', 'TiB'][exponent]}`;
};
export const time = value => new Date(value * 1000).toLocaleTimeString(languageTag(), { hour12: false });
export const date = value => new Date(value * 1000).toLocaleString(languageTag());
export const modeName = mode => t(({ local: 'Local server', rcon: 'Remote WebRCON', panel: 'RSM Web' })[mode]);
export const valueOf = (object, ...keys) => keys.map(key => object?.[key]).find(value => value != null);
export const table = (titles, rows) => `<div class="table-scroll"><table><thead><tr>${titles.map(title => `<th>${esc(t(title))}</th>`).join('')}</tr></thead><tbody>${rows.map(row =>
  `<tr>${row.map(cell => `<td>${cell}</td>`).join('')}</tr>`).join('')}</tbody></table></div>`;
export const card = (title, body, actions = '', image = '') => `<section class="card"><header class="card-header"><h2>${image ? icon(image) : ''}${t(title)}</h2><div class="actions">${actions}</div></header>${body}</section>`;
export const title = (label, intro, actions = '') => `<header class="page-title"><div><h1>${t(label)}</h1><p>${t(intro)}</p></div><div class="actions">${actions}</div></header>`;
export const download = (name, body, type) => {
  const url = URL.createObjectURL(new Blob([body], { type }));
  const link = document.createElement('a');
  link.href = url;
  link.download = name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), 1500);
};
import { Activity, Archive, ArrowRight, ArrowUp, ArrowUpRight, Ban, Box, Boxes, Braces, Check,
  ChevronDown, ChevronRight, ChevronUp, CircleAlert, Code, Cpu, Download, Ellipsis, ExternalLink, File, FileCode,
  FileJson, FilePlus, Flame, Folder, FolderOpen, FolderPlus, FolderTree, GitBranch, Info,
  KeyRound, Layers, LayoutDashboard, Link, List, LogIn, Clock3, Map, Maximize2, MemoryStick, Menu, Minimize2, Moon, NotebookPen, Package,
  Play, Plus, Power, RefreshCw, RotateCw, Save, Search, Send, Server, Settings, Shield, ShieldCheck,
  Square, Sun, Terminal, Timer, Trash2, Upload, UserCog, Users, X, Zap } from 'lucide';

const icons = {
  activity: Activity, archive: Archive, 'arrow-right': ArrowRight, 'arrow-up': ArrowUp, 'arrow-up-right': ArrowUpRight,
  ban: Ban, box: Box, boxes: Boxes, braces: Braces, check: Check, 'chevron-down': ChevronDown, 'chevron-right': ChevronRight, 'chevron-up': ChevronUp,
  'circle-alert': CircleAlert, code: Code, cpu: Cpu, download: Download, 'more-horizontal': Ellipsis,
  'external-link': ExternalLink, file: File, 'file-code': FileCode, 'file-json': FileJson, 'file-plus': FilePlus,
  flame: Flame, folder: Folder, 'folder-open': FolderOpen, 'folder-plus': FolderPlus, 'folder-tree': FolderTree,
  'git-branch': GitBranch, info: Info, 'key-round': KeyRound, layers: Layers, 'layout-dashboard': LayoutDashboard,
  link: Link, list: List, map: Map, maximize: Maximize2, 'memory-stick': MemoryStick, menu: Menu, minimize: Minimize2, moon: Moon, 'notebook-pen': NotebookPen,
  'log-in': LogIn, clock: Clock3,
  package: Package, play: Play, plus: Plus, power: Power, 'refresh-cw': RefreshCw, 'rotate-cw': RotateCw,
  save: Save, search: Search, send: Send, server: Server, settings: Settings, shield: Shield,
  'shield-check': ShieldCheck, square: Square, sun: Sun, terminal: Terminal, timer: Timer, 'trash-2': Trash2,
  upload: Upload, 'user-cog': UserCog, users: Users, x: X, zap: Zap,
};

import { t, languageTag } from './i18n/messages.js';

