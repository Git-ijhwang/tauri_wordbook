import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { safeInvoke } from "../utils/tauriApi";
// import { confirm} from "@tauri-apps/api/dialog";
import { confirm } from '@tauri-apps/plugin-dialog';


import "./SearchWord.css";

export default function SearchWord() {
  const [query, setQuery] = useState("");
  const [results, setResults] = useState<any[]>([]);

  async function handleSearch() {
    if (!query.trim()) return; // 빈 검색 방지
    try {
      console.log(query);
      const res = await invoke("find_word_cmd", { keyword: query });
      setResults(res as any[]);
    } catch (error) {
      console.error("검색 중 오류 발생:", error);
    }
  }

  async function handleDelete(english: string) {

    console.log("클릭됨.", english);

    const shouldDelete = await confirm(
      `"${english}" 단어를 삭제하시겠습니까?`,
      { title: "삭제 확인" }
    );

    if (!shouldDelete) return;

    // if (!window.confirm(`"${english}" 단어를 삭제하시겠습니까?`)) return;

    // console.log("1.");
    // try {
    //   await invoke("delete_word_cmd", { english });
    //   console.log("2.");

    //   setResults(results.filter((w) => w.english !== english));
    // } catch (error) {
    //   console.error("삭제 중 오류 발생:", error);
    // }
    const ok = await safeInvoke("delete_word_cmd", {english});
    if (ok != null) {
      alert("삭제 완료");
    }
  }

  return (
    <div className="page-container">
      <h2>단어 검색</h2>

      {/* 검색 폼 */}
      <form className="search-container"
        onSubmit={(e) => {
          e.preventDefault(); // 새로고침 방지
          handleSearch();
        }}
      >
        <input
          placeholder="검색할 단어"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
        />
        <button type="submit" className="search-btn">검색</button>
      </form>

      {/* 검색 결과 */}
      <div className="results">
        {results.length === 0 && query && (
          <p className="no-results">검색 결과가 없습니다.</p>
        )}

        {results.map((word: any) => (
          <div key={word.english} className="search-results">
          <div className="word-card">
              <strong>{word.english}</strong> - {word.meaning}
              {word.word_type && <span className="type">[{word.word_type}]</span> }
              {word.example && <p className="example">📖 {word.example}</p>}
            </div>

            <div>
            <button
              type="button"
              className="delete-btn"
              onClick={() => handleDelete(word.english)}
              >
                삭제
            </button>
          </div>
          </div>
        ))}
      </div>
    </div>
  );
}
