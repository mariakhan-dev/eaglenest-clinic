import { invoke } from '@tauri-apps/api/core';
import { AppCommandError } from './errors';

/**
 * Single typed gateway for every Rust command.
 *
 * Feature code must call this instead of `invoke` directly so error
 * normalisation, correlation ids, and future tracing stay consistent.
 */
export async function invokeCommand<TResponse>(
  command: string,
  args?: Record<string, unknown>,
): Promise<TResponse> {
  try {
    return await invoke<TResponse>(command, args);
  } catch (error) {
    throw AppCommandError.from(error);
  }
}
