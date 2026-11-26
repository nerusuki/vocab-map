"use client";

import { use } from "react";
import { useLanguage, type Language } from "./language-select.client";
import axios from "axios";

interface Vocab {
  id: number;
  word: string;
  lang: Language;
  reading?: string;
  definition?: string[];
  tags: string[];
}

async function _fetchVocab(id: number) {
  return await axios
    .get<Vocab[]>(import.meta.env.VITE_API_URL + "/vocab/full/" + id, {})
    .then((response) => response.data[0])
    .catch(() => null);
}

const promiseCache = new Map<number, ReturnType<typeof _fetchVocab>>();

function fetchVocab(id: number) {
  let promise = promiseCache.get(id);

  if (!promise) {
    promise = _fetchVocab(id);
    promiseCache.set(id, promise);
  }

  return promise;
}

export function WordDetails({ id }: { id: number }) {
  const vocab = use(fetchVocab(id));

  if (!vocab) {
    return (
      <p className="text-sm text-muted-foreground">Definition not found</p>
    );
  }

  return (
    <div className="space-y-3">
      <div>
        <h3 className="text-xl font-semibold text-foreground">{vocab.word}</h3>
        {vocab.reading && (
          <p className="text-sm text-muted-foreground">{vocab.reading}</p>
        )}
      </div>

      <div className="space-y-4">
        {vocab.definition?.slice(0, 4).map((definition, idx) => (
          <div key={idx} className="space-y-2">
            <div className="space-y-2">
              <div className="space-y-1">
                <p className="text-sm text-foreground leading-relaxed">
                  {definition}
                </p>
              </div>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
