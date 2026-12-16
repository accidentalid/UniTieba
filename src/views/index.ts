import type { Component } from 'vue'
import type { ViewName } from '../stores/workspace.ts'
import ReadingView from './ReadingView.vue'
import HomeView from './HomeView.vue'
import NewTabView from './NewTabView.vue'
import ForumsView from './ForumsView.vue'
import BarView from './BarView.vue'
import ThreadView from './ThreadView.vue'
import SearchView from './SearchView.vue'
import ProfileView from './ProfileView.vue'
import SettingsView from './SettingsView.vue'

export const VIEWS = {
  reading: ReadingView,
  home: HomeView,
  newtab: NewTabView,
  forums: ForumsView,
  bar: BarView,
  thread: ThreadView,
  search: SearchView,
  profile: ProfileView,
  settings: SettingsView
} satisfies Record<ViewName, Component>
