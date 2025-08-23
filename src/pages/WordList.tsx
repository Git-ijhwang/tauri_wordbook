import React, { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./WordList.css";

interface Definition {
  word_type?: string;
  meaning: string;
}

interface Word {
  english: string;
  definitions: Definition[];
  example?: string;
}

// export default function WordList({words}: {words:Word[]}) {
export default function WordList() {
  const [words, setWords] = useState<any[]>([]);
  const  [expanded, setExpanded] = useState<number | null>(null);

  const toggleExpand = (idx: number) => {
    setExpanded(expanded === idx? null: idx);
  };

  useEffect(() => {
    loadWords();
  }, []);

  async function loadWords() {
    const res = await invoke("find_word_cmd", { keyword: "" }); // 전체 검색
    setWords(res as any[]);
  }

  return (
    <div className="page-container">
      <h2>단어 전체 보기</h2>
      <div className="list-container">
        {words.map((word:any, idx) => (

          <div key={idx} className="word-card">
            <strong>{word.english}</strong>
            <button
              className={`v-arrow-btn ${expanded === idx ? "open":""}`}
              onClick={()=>toggleExpand(idx)} >
            </button>

            <div className={`expandable ${expanded === idx ? "expanded":""}`} >
              <ul>
                {word.definitions.map((def:any, dIdx:number) => (
                  <li key={dIdx}>
                    { def.word_type && <span className="type"> ({def.word_type}) </span> }
                    {def.meaning}
                  </li>
                ))}
                { word.examples.length > 0 && word.examples.map((ex:string, eIdx:number) =>
                ex.length > 0?  (
                    <li key={eIdx} className="example"> {ex} </li>
                ): null
                ) }
              </ul>
            </div>
          </div>

        ))}
      </div>
    </div>
  );
  

}
