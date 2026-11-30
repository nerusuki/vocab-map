"use client";

import { use, useEffect, useState, useTransition } from "react";
import {
  LANGUAGE_OPTIONS,
  LANGUAGES,
  useLanguage,
  type Language,
} from "./language-select.client";
import axios from "axios";
import { Button } from "./ui/button";
import {
  ChevronDown,
  ChevronRight,
  LanguagesIcon,
  Loader2,
  Triangle,
} from "lucide-react";
import { Select, SelectContent, SelectItem, SelectTrigger } from "./ui/select";
import {
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
} from "./ui/collapsible";
import { cn } from "~/lib/utils";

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
  const [showTranslation, setShowTranslation] = useState(false);
  const toggleTranslation = () => setShowTranslation((x) => !x);

  if (!vocab) {
    return (
      <p className="text-sm text-muted-foreground">Definition not found</p>
    );
  }

  return (
    <div className="space-y-3">
      <div className="flex justify-between">
        <div>
          <h3 className="text-xl font-semibold text-foreground">
            {vocab.word}
          </h3>
          {vocab.reading && (
            <p className="text-sm text-muted-foreground">{vocab.reading}</p>
          )}
        </div>
        <Button
          className="hover:cursor-pointer"
          variant="ghost"
          onClick={toggleTranslation}
        >
          <LanguagesIcon />
        </Button>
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
        {showTranslation && <Translation id={id} />}
      </div>
    </div>
  );
}

function Translation({ id }: { id: number }) {
  const currentLang = useLanguage?.();

  return (
    <div>
      {LANGUAGE_OPTIONS.filter(({ value }) => value !== currentLang).map(
        ({ value, label }) => (
          <Collapsible key={value} className="max-w-full">
            <CollapsibleTrigger>
              <div className="flex text-sm items-center gap-1">
                <ChevronRight
                  className={cn("in-data-[state=open]:rotate-90")}
                  size={20}
                />
                <div>
                  Show related in <b>{label}</b>
                </div>
              </div>
            </CollapsibleTrigger>
            <CollapsibleContent className="ml-8 mb-2">
              <RelatedTerms id={id} lang={value} />
            </CollapsibleContent>
          </Collapsible>
        ),
      )}
    </div>
  );
}

interface WordDistance {
  word: string;
  distance: number;
}

async function fetchRelated(id: number, lang: Language, count: number) {
  return await axios
    .get<WordDistance[]>(
      import.meta.env.VITE_API_URL + "/embedding/predict/" + id,
      {
        params: {
          lang,
          count,
        },
      },
    )
    .then((response) => response.data)
    .catch(() => null);
}

function RelatedTerms({ id, lang }: { id: number; lang: Language }) {
  const [terms, setTerms] = useState<WordDistance[] | null>(null);
  const [isPending, startTransition] = useTransition();

  useEffect(() => {
    startTransition(() => {
      fetchRelated(id, lang, 3).then(setTerms);
    });
  }, [id, lang]);

  if (isPending) {
    return <Loader2 />;
  }

  if (!terms) {
    return null;
  }

  return (
    <div className="flex flex-wrap justify-between text-sm gap-1">
      {terms.map((term) => (
        <div
          key={term.word}
          className="border-slate-600 border rounded-lg px-2 py-1 text-nowrap"
        >
          {term.word}
        </div>
      ))}
    </div>
  );
}
