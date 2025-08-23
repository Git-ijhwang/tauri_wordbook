// src/utils/tauriApi.ts
import { invoke } from "@tauri-apps/api/core";

/**
 * 안전하게 invoke 호출 (에러 발생 시 try/catch로 감쌈)
 * @param cmd Tauri command 이름
 * @param args 전달할 인자 (옵션)
 */
export async function safeInvoke<T = any>(cmd: string, args?: Record<string, any>): Promise<T | null> {
    console.log("➡️ invoke 호출 직전:", cmd, args);  // [1]

  try {
    const result = await invoke<T>(cmd, args);
    console.log("✅ invoke 성공:", cmd, result);   // [2]

    return result;
  } catch (err) {
    console.error(`❌ invoke 실패: ${cmd}`, err);
    alert(`에러 발생: ${err}`);
    return null; // 실패 시 null 반환
  }
}
