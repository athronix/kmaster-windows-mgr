import { invoke } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';

export class BoostBallService {
  static setVisible(visible: boolean): Promise<void> {
    return invoke<void>('boost_ball_set_visible', { visible });
  }

  static setExpanded(expanded: boolean): Promise<void> {
    return invoke<void>('boost_ball_set_expanded', { expanded });
  }

  static openMain(): Promise<void> {
    return invoke<void>('boost_ball_open_main');
  }

  static startDrag(): Promise<void> {
    return getCurrentWindow().startDragging();
  }
}
