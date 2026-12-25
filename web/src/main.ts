import { mount } from 'svelte';
import './app.css';
import App from './App.svelte';

// Automatically reload when a newly deployed PWA Service Worker activates
if ('serviceWorker' in navigator) {
  let reloading = false;
  navigator.serviceWorker.addEventListener('controllerchange', () => {
    if (reloading) return;
    reloading = true;
    window.location.reload();
  });
}

const app = mount(App, {
  target: document.getElementById('app')!,
});

export default app;
