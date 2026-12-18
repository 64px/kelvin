!function(t,e){var o,n,p,r;e.__SV||(window.posthog=e,e._i=[],e.init=function(i,s,a){function g(t,e){var o=e.split(".");2==o.length&&(t=t[o[0]],e=o[1]),t[e]=function(){t.push([e].concat(Array.prototype.slice.call(arguments,0)))}}(p=t.createElement("script")).type="text/javascript",p.crossOrigin="anonymous",p.async=!0,p.src=s.api_host.replace(".i.posthog.com","-assets.i.posthog.com")+"/static/array.js",(r=t.getElementsByTagName("script")[0]).parentNode.insertBefore(p,r);var u=e;for(void 0!==a?u=e[a]=[]:a="posthog",u.people=u.people||[],Object.defineProperty(u,"toString",{configurable:!0,enumerable:!0,writable:!0,value:function(t){var e="posthog";return"posthog"!==a&&(e+="."+a),t||(e+=" (stub)"),e}}),Object.defineProperty(u.people,"toString",{configurable:!0,enumerable:!0,writable:!0,value:function(){return u.toString(1)+".people (stub)"}}),o="init capture register register_once register_for_session unregister unregister_for_session getFeatureFlag getFeatureFlagResult isFeatureEnabled reloadFeatureFlags updateEarlyAccessFeatureEnrollment getEarlyAccessFeatures on onFeatureFlags onSessionId getSurveys getActiveMatchingSurveys renderSurvey canRenderSurvey getNextSurveyStep identify setPersonProperties group resetGroups setPersonPropertiesForFlags resetPersonPropertiesForFlags setGroupPropertiesForFlags resetGroupPropertiesForFlags reset get_distinct_id getGroups get_session_id get_session_replay_url alias set_config startSessionRecording stopSessionRecording sessionRecordingStarted captureException loadToolbar get_property getSessionProperty createPersonProfile opt_in_capturing opt_out_capturing has_opted_in_capturing has_opted_out_capturing clear_opt_in_out_capturing debug".split(" "),n=0;n<o.length;n++)g(u,o[n]);e._i.push([i,s,a])},e.__SV=1)}(document,window.posthog||[]);
posthog.init('phc_BNpKqnRcAsJXBKbVVfUocCVage35dpRp2L5VF6SUBkjc', {
  api_host: '/a',
  ui_host: 'https://us.posthog.com',
  defaults: '2026-08-30',
  cookieless_mode: 'always',
  person_profiles: 'never',
  autocapture: {
    dom_event_allowlist: ['click'],
    element_allowlist: ['a', 'button'],
    css_selector_ignorelist: ['.ph-no-capture'],
  },
  capture_heatmaps: true,
  capture_dead_clicks: true,
  capture_exceptions: true,
  capture_performance: { web_vitals: true, web_vitals_allowed_metrics: ['LCP', 'CLS', 'FCP', 'INP'] },
  disable_session_recording: true,
  disable_surveys: true,
});
(function () {
  var send = function (name, props) {
    posthog.capture(name, props, { send_instantly: true });
  };
  var where = function (el) {
    var tagged = el.closest('[data-ph-location]');
    if (tagged) return tagged.getAttribute('data-ph-location');
    if (el.closest('#nav')) return 'nav';
    if (el.closest('footer')) return 'footer';
    if (el.closest('main#doc')) return 'docs-body';
    var section = el.closest('section[id]');
    return section ? section.id : undefined;
  };
  var platformOf = function (file) {
    if (/macos|\.dmg/i.test(file)) return 'macos';
    if (/windows|\.exe|\.msi/i.test(file)) return 'windows';
    if (/linux|\.tar|\.appimage|\.deb|\.rpm/i.test(file)) return 'linux';
    return 'other';
  };
  var onLink = function (event) {
    if (event.type === 'auxclick' && event.button !== 1) return;
    var a = event.target instanceof Element ? event.target.closest('a[href]') : null;
    if (!a) return;
    var url = new URL(a.href, location.href);
    if (url.protocol.indexOf('http') !== 0) return;
    var dl = url.pathname.match(/\/releases\/download\/([^/]+)\/([^/]+)$/);
    if (dl) {
      send('download_clicked', { file: dl[2], version: dl[1], platform: platformOf(dl[2]), location: where(a), href: url.href });
    } else if (url.host !== location.host) {
      send('outbound_click', { href: url.origin + url.pathname, host: url.host, label: a.textContent.trim().slice(0, 60), location: where(a) });
    }
  };
  document.addEventListener('click', onLink);
  document.addEventListener('auxclick', onLink);
})();
