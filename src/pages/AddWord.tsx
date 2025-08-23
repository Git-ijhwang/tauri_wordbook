import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { safeInvoke } from "../utils/tauriApi";  // 방금 만든 유틸 불러오기
import "./AddWord.css";


export default function AddWord() {
  const [english, setEnglish] = useState("");
  // const [meaning, setMeaning] = useState("");
  const [definitions, setDefinitions] = useState([
    { meaning: "", word_type:""},
  ]);
  const [examples, setExamples] = useState([""]);
  // const [wordType, setWordType] = useState("");

  function addDefinition() {
    setDefinitions([...definitions, {meaning:"", word_type:""} ]);
  }

  function updateDefinition(index: number, field: "meaning" | "word_type", value: string) {
    console.log("Field:", field, " Value: ", value);
    const newDefs = [...definitions];
    newDefs[index][field] = value;
    setDefinitions(newDefs);
  }

  function addExample() {
    setExamples([...examples, ""]);
  }

  function updateExample (index: number, value: string) {
    const newExs = [...examples];
    newExs[index] = value;
    setExamples(newExs);
  }

  async function handleAdd() {
    // if (!english.trim() || !meaning.trim()) {return;}
    if (!english.trim() || definitions.every(def => !def.meaning.trim())) {
      alert("영어 단어와 뜻을 입력해주세요.");
      return;
    }

    // try {
    //   const existing = await invoke("find_word_cmd", {english, meaning, example, wordType});

    //   if ((existing as any[]).length > 0)  {
    //     alert("이미 존재하는 단어입니다.");
    //     return;
    //   }
    // } catch (error ) {
    //   console.error("오류:", error);
    //   return;
    // }

    // e.preventDefault();

    // 기존 단어 확인
    // const existing = await safeInvoke<any[]>("find_word_cmd", { english });
    // if (existing && existing.length > 0) {
    //   alert("이미 존재하는 단어입니다.");
    //   return;
    // }

    console.log("word: ", english);
    console.log("mean: ", definitions);
    console.log("ex: ", examples);

    try{
      await invoke("add_word_cmd", {
        english,
        definitions,
        examples,
      });

      alert("단어가 추가되었습니다.");

      setEnglish("");
      setDefinitions([ {meaning:"", word_type:""} ]);
      setExamples([""]);

    } catch (error) {
      console.error("추가 중 오류 발생:", error);
    }
  }

  return (
    <div className="page-container">
      <h2>단어 추가</h2>
      <div className="form-container">

        <input
          placeholder="영어단어"
          value={english}
          onChange={(e) => setEnglish(e.target.value)}
        />

        <div className="definitions">
          {definitions.map((def, idx) => (
            <div key={idx} className="definition-row">
              <select
                className="word-type"
                value={def.word_type}
                onChange={(e) => updateDefinition(idx, "word_type", e.target.value)}
              >
                <option value="">선택</option>
                <option value="noun">명사</option>
                <option value="verb">동사</option>
                <option value="adj">형용사</option>
                <option value="adv">부사</option>
              </select>

              <input
                className="word-meaning"
                placeholder="뜻"
                value={def.meaning}
                onChange={(e) => updateDefinition(idx, "meaning", e.target.value)}
              />
            </div>
          ))}

          <div className="button-row right">
            <button type="button" onClick={addDefinition}>
              + 뜻 추가
            </button>
          </div>

        </div>

        {/* 예제 */}
        <div className="examples">
          {examples.map((ex, idx) => (
            <input
              key={idx}
              placeholder="예제 문장"
              value={ex}
              onChange={(e) => updateExample(idx, e.target.value)}
            />
          ))}
          <div className="button-row right">
          <button type="button" onClick={addExample}>
            + 예제 추가
          </button>
          </div>
        </div>

        <button className="add-btn" onClick={handleAdd}>
          추가
        </button>
      </div>
    </div>
  );
}
