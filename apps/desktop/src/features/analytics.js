import { t, languageTag } from '../i18n/messages.js';
import { card, date, empty, esc, icon, select, table, title } from '../ui.js';
import './analytics.css';

const periods = [['7', 'Last 7 days'], ['30', 'Last 30 days'], ['90', 'Last 90 days']];
const metrics = [['visits', 'Visits'], ['uniquePlayers', 'Unique players'], ['peakOnline', 'Peak online'], ['playSeconds', 'Total play time']];
const durations = ['Under 15 min', '15–30 min', '30–60 min', '1–2 hours', '2 hours or longer'];
const formatNumber = value => new Intl.NumberFormat(languageTag(), { maximumFractionDigits:1 }).format(value);
const shortDay = value => new Intl.DateTimeFormat(languageTag(), { month:'short', day:'numeric' }).format(value*1000);
const fullDay = value => new Intl.DateTimeFormat(languageTag(), { dateStyle:'long' }).format(value*1000);
const duration = seconds => seconds == null ? '—' : seconds >= 3600 ?
  t('{count} h', {count:formatNumber(seconds/3600)}) : t('{count} min', {count:formatNumber(seconds/60)});
const metricValue = (key,value) => key === 'playSeconds' ? duration(value) : formatNumber(value);

function boundaries(days) {
  const today = new Date();
  return Array.from({length:days+1}, (_,index) => Math.floor(new Date(
    today.getFullYear(), today.getMonth(), today.getDate() - days + 1 + index,
  ).getTime()/1000));
}

export function analyticsPage(profile, period) {
  return title('Analytics', 'Explore visits, play time and peak activity for the selected instance.') +
    `<section data-analytics class="analytics-workspace stack">
      <div class="analytics-controls"><div><strong>${esc(profile.name)}</strong><p class="muted" data-analytics-snapshot></p></div>
        ${select('analytics-period','Period',periods,period)}</div>
      <div class="stack" data-analytics-results aria-busy="true">
        ${empty('activity','Loading analytics…','Reading this instance’s recorded player sessions.')}</div>
    </section>`;
}

function summary(data) {
  const returning = data.uniquePlayers ? t('{count} returning', {count:formatNumber(data.returningPlayers)}) : '';
  const rows = [
    ['Visits', formatNumber(data.visits), 'log-in', 'Sessions started in this period'],
    ['Unique players', formatNumber(data.uniquePlayers), 'users', returning],
    ['Average session', duration(data.averageSessionSeconds), 'timer', t('{count} completed sessions', { count:formatNumber(data.completedSessions) })],
    ['Peak online', formatNumber(data.peakOnline), 'activity', 'Highest observed simultaneous player count'],
    ['Total play time', duration(data.playSeconds), 'clock', 'Time spent within the selected period'],
  ];
  return `<div class="analytics-metrics">${rows.map(([label,value,image,note])=>`<article class="card analytics-metric">
    <span>${icon(image)}${esc(t(label))}</span><strong>${esc(value)}</strong><small>${esc(t(note))}</small></article>`).join('')}</div>`;
}

function trendCard() {
  return card('Daily activity', `<div class="card-pad stack"><div class="analytics-tabs" aria-label="${esc(t('Daily metric'))}">
    ${metrics.map(([id,label])=>`<button type="button" class="button quiet" data-analytics-metric="${id}">${esc(t(label))}</button>`).join('')}
    </div><div data-analytics-chart></div><output class="analytics-day-value" data-analytics-day aria-live="polite"></output></div>`, '', 'activity');
}

function histogram(data) {
  const max = Math.max(1,...data.durationBuckets);
  const content = data.completedSessions ? `<ol class="analytics-histogram">${durations.map((label,index)=>{
    const count = data.durationBuckets[index];
    return `<li><span>${esc(t(label))}</span><span class="analytics-progress"><i style="--fill:${100*count/max}%"></i></span>
      <strong>${esc(formatNumber(count))}</strong></li>`;
  }).join('')}</ol>` : `<p class="muted">${esc(t('No completed sessions started in this period.'))}</p>`;
  return card('Session duration', `<div class="card-pad">${content}</div>`, '', 'timer');
}

function playerTable(data) {
  return card('Players by time spent', table(['Player','Visits','Total play time'], data.topPlayers.map(player=>[
    `<button type="button" class="button quiet player-name" data-analytics-player="${esc(player.steam)}">${icon('user-cog')}${esc(player.name)}</button>`,
    esc(formatNumber(player.visits)), esc(duration(player.playSeconds)),
  ])), '', 'users');
}

export function mountAnalytics(host, profile, call, signal, options) {
  if (!host || !profile) return;
  const results = host.querySelector('[data-analytics-results]');
  const timestamp = host.querySelector('[data-analytics-snapshot]');
  let revision = 0, selected = 0, data;
  function selectDay(index, focus = false) {
    selected = index;
    const day = data.days[index];
    for (const button of host.querySelectorAll('[data-day-index]')) {
      const active = Number(button.dataset.dayIndex) === index;
      button.setAttribute('aria-pressed', String(active));
      button.tabIndex = active ? 0 : -1;
      if (active && focus) button.focus();
    }
    host.querySelector('[data-analytics-day]').textContent = `${fullDay(day.start)} · ${metricValue(options.metric,day[options.metric])}`;
  }
  function drawTrend() {
    const metric = options.metric;
    const max = Math.max(1,...data.days.map(day=>day[metric]));
    for (const tab of host.querySelectorAll('[data-analytics-metric]')) tab.setAttribute('aria-pressed', String(tab.dataset.analyticsMetric === metric));
    const plot = host.querySelector('[data-analytics-chart]');
    const label = t(metrics.find(([id])=>id===metric)[1]);
    plot.innerHTML = `<div class="analytics-scale"><span>${esc(metricValue(metric,max))}</span><span>${esc(metricValue(metric,0))}</span></div>
      <div class="analytics-chart-scroll"><div class="analytics-bars" role="group" aria-label="${esc(label)}" style="--bucket-count:${data.days.length}">
      ${data.days.map((day,index)=>{
        const value = `${fullDay(day.start)} · ${metricValue(metric,day[metric])}`;
        return `<button type="button" data-day-index="${index}" aria-label="${esc(value)}" title="${esc(value)}"><i style="--fill:${100*day[metric]/max}%"></i></button>`;
      }).join('')}</div></div><div class="analytics-axis"><span>${esc(shortDay(data.days[0].start))}</span><span>${esc(shortDay(data.days.at(-1).start))}</span></div>`;
    selectDay(selected);
  }
  async function refresh() {
    const request = ++revision;
    data = null;
    timestamp.textContent = '';
    results.setAttribute('aria-busy','true');
    results.innerHTML = empty('activity','Loading analytics…','Reading this instance’s recorded player sessions.');
    try {
      const snapshot = await call('player_analytics',{id:profile.id,boundaries:boundaries(Number(options.period))});
      if (signal.aborted || revision !== request) return;
      data = snapshot;
      timestamp.textContent = t('Snapshot at {time}',{time:date(data.sampledAt)});
      if (!data.uniquePlayers) {
        results.innerHTML = empty('users','No player sessions in this period',data.earliestSession ?
          t('First recorded session · {time}',{time:date(data.earliestSession)}) : 'Analytics will appear as RustForge observes player sessions.');
      } else {
        selected = data.days.length - 1;
        results.innerHTML = summary(data) + trendCard() + `<div class="analytics-secondary">${histogram(data)}${playerTable(data)}</div>` +
          `<p class="muted analytics-note">${esc(t('Times use your local time zone. Averages use completed sessions that started in the selected period.'))}</p>`;
        drawTrend();
      }
    } catch (error) {
      if (!signal.aborted && revision === request) results.innerHTML = empty('circle-alert','Could not load analytics',String(error));
    } finally {
      if (!signal.aborted && revision === request) results.setAttribute('aria-busy','false');
    }
  }
  host.addEventListener('change',event=>{
    if (event.target.name === 'analytics-period') { options.period = event.target.value; refresh(); }
  },{signal});
  host.addEventListener('click',async event=>{
    const button = event.target.closest('button');
    if (!button || !data) return;
    if (button.dataset.analyticsMetric) { options.metric = button.dataset.analyticsMetric; drawTrend(); }
    if (button.dataset.dayIndex != null) selectDay(Number(button.dataset.dayIndex));
    if (button.dataset.analyticsPlayer) {
      try { await call('open_player_profile',{id:profile.id,steam:button.dataset.analyticsPlayer}); }
      catch (error) { if (!signal.aborted) options.notify(String(error),'error'); }
    }
  },{signal});
  host.addEventListener('keydown',event=>{
    if (!data || event.target.dataset.dayIndex == null) return;
    const last = data.days.length - 1;
    const next = { ArrowLeft:Math.max(0,selected-1), ArrowRight:Math.min(last,selected+1), Home:0, End:last }[event.key];
    if (next != null) { event.preventDefault(); selectDay(next,true); }
  },{signal});
  refresh();
}
