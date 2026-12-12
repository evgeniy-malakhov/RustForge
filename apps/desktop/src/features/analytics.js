import { t, languageTag } from '../i18n/messages.js';
import { card, date, esc, icon, select, table, title } from '../ui.js';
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
const noActivity = () => `<p class="muted">${esc(t('No activity yet'))}</p>`;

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
      <div data-analytics-quality hidden></div>
      <div class="stack" data-analytics-results aria-busy="true">
        <div data-widget="summary">${summary(null)}</div><div data-widget="trend">${trendCard()}</div>
        <div class="analytics-secondary"><div data-widget="histogram">${histogram(null)}</div>
        <div data-widget="players">${playerTable(null)}</div></div></div>
      <p class="muted analytics-note">${esc(t('Times use your local time zone. Averages use completed sessions that started in the selected period.'))}</p>
    </section>`;
}

function summary(data) {
  const active=data?.uniquePlayers>0;
  const returning = active ? t('{count} returning', {count:formatNumber(data.returningPlayers)}) : '';
  const rows = [
    ['Visits', active ? formatNumber(data.visits) : '—', 'log-in', 'Sessions started in this period'],
    ['Unique players', active ? formatNumber(data.uniquePlayers) : '—', 'users', returning],
    ['Average session', duration(data?.averageSessionSeconds), 'timer', active ? t('{count} completed sessions', {count:formatNumber(data.completedSessions)}) : ''],
    ['Peak online', active ? formatNumber(data.peakOnline) : '—', 'activity', 'Highest observed simultaneous player count'],
    ['Total play time', active ? duration(data.playSeconds) : '—', 'clock', 'Time spent within the selected period'],
  ];
  return `<div class="analytics-metrics">${rows.map(([label,value,image,note])=>`<article class="card analytics-metric">
    <span>${icon(image)}${esc(t(label))}</span><strong>${esc(value)}</strong><small>${esc(t(data ? (value==='—' ? 'No activity yet' : note) : 'Loading analytics…'))}</small></article>`).join('')}</div>`;
}

function trendCard() {
  return card('Daily activity', `<div class="card-pad stack"><div class="analytics-tabs" aria-label="${esc(t('Daily metric'))}">
    ${metrics.map(([id,label])=>`<button type="button" class="button quiet" data-analytics-metric="${id}">${esc(t(label))}</button>`).join('')}
    </div><div data-analytics-chart><p class="muted">${esc(t('Loading analytics…'))}</p></div><output class="analytics-day-value" data-analytics-day aria-live="polite"></output></div>`, '', 'activity');
}

function histogram(data) {
  const max = Math.max(1,...(data?.durationBuckets ?? []));
  const content = data?.completedSessions ? `<ol class="analytics-histogram">${durations.map((label,index)=>{
    const count = data.durationBuckets[index];
    return `<li><span>${esc(t(label))}</span><span class="analytics-progress"><i style="--fill:${100*count/max}%"></i></span>
      <strong>${esc(formatNumber(count))}</strong></li>`;
  }).join('')}</ol>` : data ? noActivity() : `<p class="muted">${esc(t('Loading analytics…'))}</p>`;
  return card('Session duration', `<div class="card-pad">${content}</div>`, '', 'timer');
}

function playerTable(data) {
  return card('Players by time spent', data?.topPlayers.length ? table(['Player','Visits','Total play time'], data.topPlayers.map(player=>[
    `<button type="button" class="button quiet player-name" data-analytics-player="${esc(player.steam)}">${icon('user-cog')}${esc(player.name)}</button>`,
    esc(formatNumber(player.visits)), esc(duration(player.playSeconds)),
  ])) : `<div class="card-pad">${data ? noActivity() : `<p class="muted">${esc(t('Loading analytics…'))}</p>`}</div>`, '', 'users');
}

export function mountAnalytics(host, profile, call, signal, options) {
  if (!host || !profile) return;
  const results = host.querySelector('[data-analytics-results]');
  const timestamp = host.querySelector('[data-analytics-snapshot]');
  const quality=host.querySelector('[data-analytics-quality]');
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
    for (const tab of host.querySelectorAll('[data-analytics-metric]')) tab.setAttribute('aria-pressed', String(tab.dataset.analyticsMetric === metric));
    const plot = host.querySelector('[data-analytics-chart]');
    host.querySelector('[data-analytics-day]').textContent='';
    if (!data.days.some(day=>day[metric]>0)) { plot.innerHTML=noActivity(); return; }
    const max = Math.max(...data.days.map(day=>day[metric]));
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
    quality.hidden=true;
    const widget = name => results.querySelector(`[data-widget="${name}"]`);
    widget('summary').innerHTML=summary(null);
    widget('trend').innerHTML=trendCard();
    widget('histogram').innerHTML=histogram(null);
    widget('players').innerHTML=playerTable(null);
    try {
      const snapshot = await call('player_analytics',{id:profile.id,boundaries:boundaries(Number(options.period))});
      if (signal.aborted || revision !== request) return;
      data = snapshot;
      timestamp.textContent = t('Snapshot at {time}',{time:date(data.sampledAt)});
      if(data.gapDetected){ quality.hidden=false; quality.className='notice'; quality.textContent=t('Player telemetry history has a gap.'); }
      selected = data.days.length - 1;
      const jobs=[() => {widget('summary').innerHTML=summary(snapshot);},drawTrend,
        () => {widget('histogram').innerHTML=histogram(snapshot);},() => {widget('players').innerHTML=playerTable(snapshot);}];
      await Promise.all(jobs.map(render=>new Promise((resolve,reject)=>requestAnimationFrame(()=>{
        try { if (!signal.aborted && revision===request) render(); resolve(); } catch(error) { reject(error); }
      }))));
    } catch (error) {
      if (!signal.aborted && revision === request) {
        quality.hidden=false; quality.className='notice error'; quality.textContent=t(String(error));
        results.querySelectorAll('.analytics-metric small,[data-analytics-chart],[data-widget="histogram"] .card-pad,[data-widget="players"] .card-pad')
          .forEach(element=>{element.textContent=t('Analytics unavailable');});
      }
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
